use std::path::{Path, PathBuf};

/// A path under the project root (the folder that holds `engine/`, `data/` and `decks/`), for the
/// tools' default paths and for tests.
pub fn repo_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(relative)
}
