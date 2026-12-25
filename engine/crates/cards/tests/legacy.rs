//! The older card format: refusal, the pinned file, and the translation of each pinned card.

use optcg_cards::testing::{set_db, test_db};
use optcg_cards::legacy::{Pins, translate};
use serde_json::json;

#[test]
fn an_old_card_with_no_pin_is_refused() {
    let db = set_db("1.46b");
    let held = db.def(db.idx("OP05-047").unwrap());
    assert!(held.legacy_only);
    assert!(held.unsupported.contains("legacy.cardActions"), "{:?}", held.unsupported);
    let ideo = db.def(db.idx("OP04-077").unwrap());
    assert!(!ideo.legacy_only && ideo.unsupported.is_empty(), "pinned: {:?}", ideo.unsupported);
    assert_eq!(ideo.actions.len(), 1);
}

/// Every pinned card loads: its translation is the pinned one, with no setting unread and no piece
/// missing. The twin test reads the file alone, so only this one reads the translator.
#[test]
fn every_pinned_card_loads_as_pinned() {
    let db = set_db("1.46b");
    let pins: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(optcg_cards::repo_path("engine/cards/legacy-1.46b.json")).unwrap()).unwrap();
    let mut n = 0;
    for (id, entry) in pins["cards"].as_object().unwrap() {
        let def = db.def(db.idx(id).unwrap());
        assert!(def.unsupported.is_empty() && !def.legacy_only && def.legacy, "{id}: {:?}", def.unsupported);
        assert_eq!(def.actions.len(), entry["actions"].as_array().unwrap().len(), "{id}");
        n += 1;
    }
    assert_eq!(n, 38);
}

/// A translation that reads every setting but isn't the pinned one is refused all the same, and so
/// is the pinned card's data under another id.
#[test]
fn a_known_combination_that_is_not_pinned_stays_refused() {
    let real = changed("OP04-077", |_| {});
    let other_id = real.replacen("OP04-077\t", "OP04-078\t", 1);
    let once = changed("OP05-013", |a| a["actionTrigger"]["OncePerTurn"] = json!(true));
    let db = test_db(&(real + &other_id + &once));
    let state = |id: &str| db.def(db.idx(id).unwrap()).unsupported.clone();
    assert!(state("OP04-077").is_empty(), "the pinned card's own data");
    assert_eq!(state("OP04-078").into_iter().collect::<Vec<_>>(), ["legacy.cardActions"], "no pin for this id");
    assert_eq!(state("OP05-013").into_iter().collect::<Vec<_>>(), ["legacy.cardActions"], "not the pinned translation");
}

#[test]
fn a_setting_nobody_reads_is_named_and_refuses_the_card() {
    let db = test_db(
        "T-001\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":1,\"cardActions\":[{\"actionTrigger\":{\"Passive\":true,\"Fancy\":3},\"actionEffect\":{\"Blocker\":true,\"Odd\":true}}]}}\n",
    );
    let card = db.def(db.idx("T-001").unwrap());
    assert!(card.unsupported.contains("legacy.Fancy"), "{:?}", card.unsupported);
    assert!(card.unsupported.contains("legacy.Odd"), "{:?}", card.unsupported);
    assert!(card.unsupported.contains("legacy.cardActions"));
}

#[test]
fn a_translation_that_is_not_the_pinned_one_does_not_hold() {
    let raw = [json!({"actionTrigger": {"Passive": true}, "actionEffect": {"Blocker": true}})];
    let t = translate(1, 2, &raw);
    assert!(t.unread.is_empty());
    let pin = |actions: serde_json::Value| Pins::parse(&json!({"cards": {"T-1": {"actions": actions, "data": t.data}}}).to_string()).unwrap();
    let pin_of = |data: &str| Pins::parse(&json!({"cards": {"T-1": {"actions": t.actions, "data": data}}}).to_string()).unwrap();
    assert!(pin(json!(t.actions)).holds("T-1", &t));
    assert!(!pin_of("0000000000000000").holds("T-1", &t), "the data of the card changed");
    assert!(!pin(json!([])).holds("T-1", &t));
    assert!(!pin(json!(t.actions)).holds("T-2", &t));
    let other = translate(1, 2, &[json!({"actionTrigger": {"Passive": true}, "actionEffect": {"Blocker": true, "Rush": true}})]);
    assert!(!pin(json!(t.actions)).holds("T-1", &other), "an unread setting never holds");
}

/// Writes the translation of every id in `LEGACY_IDS` (a file of ids) as a pinned file to
/// `LEGACY_PIN_OUT`. A person reads the result against the cards' words before it is pinned:
/// `cargo test -p optcg_cards --test legacy -- --ignored write_the_pin_file`.
#[test]
#[ignore = "writes the file the pins are read from"]
fn write_the_pin_file() {
    let (ids, out) = match (std::env::var("LEGACY_IDS"), std::env::var("LEGACY_PIN_OUT")) {
        (Ok(i), Ok(o)) => (i, o),
        _ => panic!("set LEGACY_IDS and LEGACY_PIN_OUT"),
    };
    let wanted: Vec<String> = std::fs::read_to_string(ids).unwrap().split_whitespace().map(str::to_owned).collect();
    let dump = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).unwrap();
    let mut cards = serde_json::Map::new();
    for line in dump.lines() {
        let Some((id, json)) = line.split_once('\t') else { continue };
        if !wanted.iter().any(|w| w == id) {
            continue;
        }
        let def: serde_json::Value = serde_json::from_str(json).unwrap();
        let def = &def["cardDefinition"];
        let raw = def["cardActions"].as_array().unwrap();
        let t = translate(def["cardType"].as_u64().unwrap() as u8, def["cardCost"].as_i64().unwrap() as i8, raw);
        assert!(t.unread.is_empty(), "{id}: unread {:?}", t.unread);
        cards.insert(id.to_owned(), json!({"name": def["characterName"], "data": t.data, "actions": t.actions}));
    }
    assert_eq!(cards.len(), wanted.len(), "an id is not in the 1.46b dump");
    let file = json!({"sim": "1.46b", "cards": cards});
    std::fs::write(out, serde_json::to_string_pretty(&file).unwrap() + "\n").unwrap();
}

// ---------------------------------------------------------------------------------------------
// Twins: newer cards with the same words

const TEXT_KEYS: [&str; 6] = ["GrantEffect", "InternalDesc", "InternalDescription", "Description", "ButtonText", "temp"];

/// A card's action with numbers, names and the sim's text keys taken out, so that two actions with
/// the same words and other numbers or types are equal.
fn norm(v: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    let dropped = |x: &Value| match x {
        Value::Null | Value::Bool(false) => true,
        Value::Object(o) => o.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::String(s) => s.is_empty() || s == "S",
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::Bool(true) => false,
    };
    match v {
        Value::Object(o) => Value::Object(
            o.iter()
                .filter(|(k, _)| !TEXT_KEYS.contains(&k.as_str()))
                .map(|(k, x)| (k.clone(), norm(x)))
                .filter(|(_, x)| !dropped(x))
                .collect(),
        ),
        Value::Array(a) if !a.is_empty() && a.iter().all(|x| x.is_number()) => json!(["N"]),
        Value::Array(a) if !a.is_empty() && a.iter().all(|x| x.is_string()) => json!(["S"]),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Number(n) if n.as_f64() == Some(0.0) => json!(0),
        Value::Number(_) => json!("N"),
        Value::String(s) if s.is_empty() => json!(""),
        Value::String(_) => json!("S"),
        other => other.clone(),
    }
}

fn leaves(v: &serde_json::Value, path: &str, out: &mut std::collections::BTreeSet<String>) {
    match v {
        serde_json::Value::Object(o) => o.iter().for_each(|(k, x)| leaves(x, &format!("{path}/{k}"), out)),
        serde_json::Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| leaves(x, &format!("{path}[{i}]"), out)),
        leaf => {
            out.insert(format!("{path}={leaf}"));
        }
    }
}

/// Where two normalised actions differ, as `path=value` for each side.
fn differences(a: &serde_json::Value, b: &serde_json::Value) -> Vec<String> {
    let (mut x, mut y) = (Default::default(), Default::default());
    leaves(&norm(a), "", &mut x);
    leaves(&norm(b), "", &mut y);
    x.symmetric_difference(&y).cloned().collect()
}

/// For each pinned ability the file names a newer card with the same words (or the same shape), and
/// what still differs once numbers, names and text are taken out: nothing, or only the DON!! x1 and
/// the "no way out" flag of a step that picks nobody. An ability with no twin is listed too, so that
/// a person reads it against the card's words (the report has the table).
#[test]
fn every_pinned_ability_equals_its_newer_twin() {
    let pins: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(optcg_cards::repo_path("engine/cards/legacy-1.46b.json")).unwrap()).unwrap();
    let dump = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).unwrap();
    let mut defs = std::collections::HashMap::new();
    for line in dump.lines() {
        if let Some((id, json)) = line.split_once('\t') {
            let v: serde_json::Value = serde_json::from_str(json).unwrap();
            defs.insert(id.to_owned(), v["cardDefinition"]["actionV3s"].clone());
        }
    }
    let (mut twinned, mut alone) = (0, 0);
    for (id, entry) in pins["cards"].as_object().unwrap() {
        let actions = entry["actions"].as_array().unwrap();
        let mut seen = vec![false; actions.len()];
        for tw in entry["twins"].as_array().unwrap() {
            let k = tw["ability"].as_u64().unwrap() as usize;
            let (twin_id, twin_k) = tw["twin"].as_str().unwrap().split_once('#').unwrap();
            let twin = &defs[twin_id][twin_k.parse::<usize>().unwrap()];
            let mut want: Vec<String> = tw["differs"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_owned()).collect();
            want.sort();
            let mut got = differences(&actions[k], twin);
            got.sort();
            assert_eq!(got, want, "{id} ability {k} against {twin_id}#{twin_k}");
            seen[k] = true;
            twinned += 1;
        }
        for k in entry["no_twin"].as_array().unwrap() {
            let k = k.as_u64().unwrap() as usize;
            assert!(!seen[k], "{id} ability {k} is listed twice");
            seen[k] = true;
            alone += 1;
        }
        assert!(seen.iter().all(|&s| s), "{id}: an ability is neither twinned nor listed as alone");
    }
    assert_eq!((twinned, alone), (38, 10), "the abilities with a twin and without");
}

// ---------------------------------------------------------------------------------------------
// Round 2: the pin covers the card's own data, and counts other than 1 are refused

/// The dump line of a card of the 1.46b set, with `edit` applied to its first old action.
fn changed(id: &str, edit: impl Fn(&mut serde_json::Value)) -> String {
    let dump = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).unwrap();
    let line = dump.lines().find(|l| l.starts_with(&format!("{id}\t"))).expect("the card");
    let mut v: serde_json::Value = serde_json::from_str(line.split_once('\t').unwrap().1).unwrap();
    edit(&mut v["cardDefinition"]["cardActions"][0]);
    format!("{id}\t{v}\n")
}

/// The translator reads a setting and drops it (`Passive` of a [Blocker], `Mandatory`, a count of
/// 2 where it takes 1): the translation is then the pinned one, and only the pin of the data refuses
/// the card.
#[test]
fn a_setting_the_translation_drops_still_refuses_the_card() {
    type Edit = fn(&mut serde_json::Value);
    let cases: [(&str, Edit); 4] = [
        ("OP04-077", |a| a["actionTrigger"]["Passive"] = json!(false)),
        ("OP03-044", |a| a["actionTrigger"]["Mandatory"] = json!(false)),
        ("OP05-041", |a| a["actionEffect"]["DrawAfterTrash"] = json!(false)),
        ("OP05-014", |a| a["actionEffect"]["OnlyColors"] = json!([1])),
    ];
    for (id, edit) in cases {
        let db = test_db(&changed(id, edit));
        let card = db.def(db.idx(id).unwrap());
        assert!(card.unsupported.contains("legacy.cardActions"), "{id}: {:?}", card.unsupported);
        assert!(card.actions.is_empty() && card.legacy_only, "{id}");
    }
    let same = test_db(&changed("OP04-077", |_| {}));
    assert!(same.def(same.idx("OP04-077").unwrap()).unsupported.is_empty(), "the unchanged data plays");
}

/// "Look at 5 cards ... reveal up to 1" taking 2, "rest up to 1" resting 2: the translation has no
/// word for it, so a count other than 1 is refused by name.
#[test]
fn a_count_other_than_one_is_refused_by_name() {
    for (id, name) in [("OP01-016", "HandTopDeck"), ("OP05-025", "RestOpponentCharacter"), ("OP05-042", "OpponentCharacterCantAttack")] {
        let db = test_db(&changed(id, |a| a["actionEffect"][name] = json!(2)));
        let card = db.def(db.idx(id).unwrap());
        assert!(card.unsupported.contains(&format!("legacy.{name}")), "{id}: {:?}", card.unsupported);
    }
}

/// Every setting of every old action of the 38 cards, changed one at a time (a flag flipped, a count
/// raised by one, a list given a member), and every setting that the dump doesn't write added: no
/// change leaves the card playable. Review 10 found 196 such changes with the pin of the translation
/// alone; the hash of the data closes them.
#[test]
fn no_single_change_of_a_pinned_cards_data_leaves_it_playable() {
    use serde_json::Value;
    let pins = Pins::parse(&std::fs::read_to_string(optcg_cards::repo_path("engine/cards/legacy-1.46b.json")).unwrap()).unwrap();
    let dump = std::fs::read_to_string(optcg_cards::repo_path("data/1.46b/cards.jsonl")).unwrap();
    let (mut cases, mut playable) = (0, Vec::new());
    for line in dump.lines() {
        let Some((id, json)) = line.split_once('\t') else { continue };
        if !pins.ids().any(|p| p == id) {
            continue;
        }
        let def: Value = serde_json::from_str(json).unwrap();
        let def = &def["cardDefinition"];
        let (ty, cost) = (def["cardType"].as_u64().unwrap() as u8, def["cardCost"].as_i64().unwrap() as i8);
        let raw = def["cardActions"].as_array().unwrap().clone();
        assert!(pins.holds(id, &translate(ty, cost, &raw)), "{id} holds unchanged");
        for (a, action) in raw.iter().enumerate() {
            for section in ["actionTrigger", "actionEffect"] {
                let keys: Vec<String> = action[section].as_object().unwrap().keys().cloned().collect();
                for key in keys.iter().map(String::as_str).chain(["ANewSetting"]) {
                    let old = action[section].get(key).cloned().unwrap_or(Value::Null);
                    let new = match &old {
                        Value::Bool(b) => Value::Bool(!b),
                        Value::Number(n) => serde_json::json!(n.as_i64().unwrap_or(0) + 1),
                        Value::Array(l) => {
                            let mut l = l.clone();
                            l.push(serde_json::json!(1));
                            Value::Array(l)
                        }
                        Value::String(s) => serde_json::json!(format!("{s}x")),
                        _ => serde_json::json!(true),
                    };
                    let mut changed = raw.clone();
                    changed[a][section][key] = new;
                    cases += 1;
                    if pins.holds(id, &translate(ty, cost, &changed)) {
                        playable.push(format!("{id} action {a} {section}.{key}"));
                    }
                }
            }
        }
    }
    assert!(cases > 10_000, "{cases} changes tried");
    assert!(playable.is_empty(), "{} changes leave a card playable: {playable:?}", playable.len());
}

/// Round 3 (c): a card with both formats would play both. None exists; it is refused by name.
#[test]
fn a_card_with_both_formats_is_refused() {
    let db = test_db(
        "T-001\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":2,\"cardActions\":[{\"actionTrigger\":{\"Passive\":true},\"actionEffect\":{\"Blocker\":true}}],\"actionV3s\":[{\"proc\":{\"Passive\":true},\"steps\":[{\"details\":{},\"target\":[],\"effect\":{\"Blocker\":true}}]}]}}\n",
    );
    let card = db.def(db.idx("T-001").unwrap());
    assert!(card.unsupported.contains("legacy.bothFormats"), "{:?}", card.unsupported);
}

/// Round 3 (d): the hash covers what isn't default. A setting a later sim writes with its default
/// value changes nothing, so the 38 don't all turn grey for one new field; any other value does.
#[test]
fn a_setting_written_with_its_default_leaves_the_card_playable() {
    let plain = test_db(&changed("OP04-077", |_| {}));
    let with_default = test_db(&changed("OP04-077", |a| {
        a["actionEffect"]["ANewSetting"] = json!(0);
        a["actionTrigger"]["AnotherNewOne"] = json!(false);
        a["actionEffect"]["AList"] = json!([]);
    }));
    let state = |db: &optcg_cards::CardDb| db.def(db.idx("OP04-077").unwrap()).unsupported.clone();
    assert!(state(&plain).is_empty() && state(&with_default).is_empty(), "{:?}", state(&with_default));
    let with_value = test_db(&changed("OP04-077", |a| a["actionEffect"]["ANewSetting"] = json!(1)));
    assert!(!state(&with_value).is_empty(), "a value other than the default refuses");
}
