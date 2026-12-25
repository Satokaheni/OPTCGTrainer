//! What a test board needs from the rules engine, as plain data and without a window. Every call
//! takes one seat's point of view, and nothing here reads a card that seat can't know, unless
//! the caller turns on show-everything for a test game.

pub mod board;
pub mod cases;
pub mod decks;
pub mod detail;
pub mod log;
pub mod options;
pub mod playtest;
pub mod popup;
pub mod replay;
mod repeat;
pub mod rewordings;
pub mod session;
pub mod step;
pub mod warning;
pub mod whynot;
