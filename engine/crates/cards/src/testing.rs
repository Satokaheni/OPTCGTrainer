//! Card databases for tests in every crate. Built only with the `testing` feature, because
//! `test_db` cards skip the text check.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::def::{CardDb, OLD_TESTED, Tested};
use crate::repo_path;

/// The real card data, loaded once per test process.
pub fn real_db() -> Arc<CardDb> {
    static DB: OnceLock<Arc<CardDb>> = OnceLock::new();
    DB.get_or_init(|| {
        let db = CardDb::load(&repo_path("data/cards_dump.jsonl"), &repo_path("data/card_text.jsonl"))
            .expect("real card data loads");
        Arc::new(db)
    })
    .clone()
}

/// Synthetic cards from inline `ID<TAB>json` lines, for rules tests.
///
/// Each line needs the dump's `{"cardDefinition": {...}}` wrapper, for example
/// `"T-001\t{\"cardDefinition\":{\"cardType\":1,\"cardCost\":2}}\n"`.
pub fn test_db(extra_jsonl: &str) -> Arc<CardDb> {
    let db = CardDb::from_sources("<inline cards>", extra_jsonl, "<no text>", "", Tested::All)
        .expect("inline test cards parse");
    Arc::new(db)
}

/// Like [`test_db`], with the cards `old` flagged as read from the sim's older format (`CardDef::legacy`).
/// Their actions are written in the newer format, as the translation gives them.
pub fn old_format_db(extra_jsonl: &str, old: &[&str]) -> Arc<CardDb> {
    let mut db = CardDb::from_sources("<inline cards>", extra_jsonl, "<no text>", "", Tested::All)
        .expect("inline test cards parse");
    db.mark_legacy(old);
    Arc::new(db)
}

/// A card set under `data/`, such as `1.45b`, with its deck rules, loaded once per test process.
/// Its tested cards are always the 30 of `1.44a`, so a test doesn't change as the real list grows.
pub fn set_db(name: &str) -> Arc<CardDb> {
    static SETS: OnceLock<Mutex<HashMap<String, Arc<CardDb>>>> = OnceLock::new();
    let mut sets = SETS.get_or_init(Mutex::default).lock().expect("set cache");
    sets.entry(name.to_owned())
        .or_insert_with(|| {
            let folder = repo_path(&format!("data/{name}"));
            let db = CardDb::load_set(name, &folder.join("cards.jsonl"), &folder.join("rules.json"), OLD_TESTED)
                .expect("the card set loads");
            Arc::new(db)
        })
        .clone()
}
