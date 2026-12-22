//! The sim's formats, to and from the engine: its state tables, its action JSON, its log lines,
//! and what its bridge does that recordings therefore lack.

pub mod actions;
pub mod export;
pub mod forced_win;
pub mod import;
pub mod log;
pub mod seat_rules;
pub mod sim_game;
pub mod version;

pub use actions::{
    TranslateError, canonical_don_clicks, don_number_of, don_spot_of, from_sim_action, from_sim_action_with, is_don_number,
    order_like_sim, to_sim_action, to_sim_action_with,
};
pub use export::{don_cards_difference, export_state, sim_turn, sim_turn_player};
pub use forced_win::Search;
pub use import::{ImportError, engine_turn, import_start, import_table, resync_after_redraw, resync_deck_order};
pub use log::{LogMemory, log_lines, log_lines_tracked};
pub use seat_rules::SeatRules;
pub use sim_game::SimGame;
pub use version::{RecordVersion, normalize, record_version, state_version};
