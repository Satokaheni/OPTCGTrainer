//! Card databases for tests in every crate. Built only with the `testing` feature, because
//! `test_db` cards skip the text check.

use std::sync::{Arc, OnceLock};

use crate::def::CardDb;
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
    let db = CardDb::from_sources("<inline cards>", extra_jsonl, "<no text>", "", true)
        .expect("inline test cards parse");
    Arc::new(db)
}
