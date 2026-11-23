//! The order in which one step's effect settings run: the order they appear in 1.45a
//! `DoV3ActionStep` (634-2627), whatever the card text's order.

use optcg_cards::v3;

use super::ActiveEffect;
use super::steps::Flow;
use crate::events::Event;
use crate::state::Game;

/// Runs one setting of the step if the step has it. `Some` ends the step there and goes on with
/// that flow.
pub(crate) type Run = fn(&mut Game, &ActiveEffect, &v3::Step, &mut Vec<Event>) -> Option<Flow>;

/// Each implemented setting, by its sim name, in `DoV3ActionStep` order.
pub(crate) const FLAGS: [(&str, Run); 17] = [
    ("StartTopDeck", Game::start_top_deck),
    ("StartTopDeckFromTrash", Game::start_top_deck_from_trash),
    ("DonTap", Game::rest_don_cost),
    ("DrawCards", Game::draw_cards),
    ("CantPlayAnyCharactersToField", Game::lock_character_plays),
    ("TrashSelf", Game::trash_self),
    ("RestSelf", Game::rest_self),
    ("DeployCharacter", Game::deploy_character),
    ("CantAttack", Game::stop_attacks),
    ("BuffPower", Game::buff_power),
    ("BuffCombatPower", Game::buff_combat_power),
    ("GainUnblockable", Game::gain_unblockable),
    ("Silence", Game::silence),
    ("TrashCard", Game::trash_card),
    ("SendToHand", Game::send_to_hand),
    ("SendToDeckBottom", Game::send_to_deck_bottom),
    ("ForceOpponent", Game::force_opponent),
];

/// The names in [`FLAGS`], in order.
pub const FLAG_ORDER: &[&str] = &names();

const fn names() -> [&'static str; FLAGS.len()] {
    let mut out = [""; FLAGS.len()];
    let mut i = 0;
    while i < FLAGS.len() {
        out[i] = FLAGS[i].0;
        i += 1;
    }
    out
}
