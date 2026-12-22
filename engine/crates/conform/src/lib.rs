//! The replay test: plays each recorded sim game through the Rust engine and holds the engine to
//! the sim's options, tables and reveals, excusing only the differences written down in
//! `engine/docs/differences.md`.

pub mod by_text;
pub mod differences;
pub mod follow;
pub mod gaps;
pub mod load;
pub mod old_format;
pub mod replay;
pub mod report;
pub mod reveals;
pub mod run;
pub mod tested;

pub use follow::{Follow, FollowError, FollowSetup, FollowStatus};
