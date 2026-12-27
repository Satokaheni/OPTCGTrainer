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
pub(crate) const FLAGS: [(&str, Run); 58] = [
    ("EndCombat", Game::end_combat),
    ("StartTopDeck", Game::start_top_deck),
    ("StartTopDeckFromTrash", Game::start_top_deck_from_trash),
    ("DonTap", Game::rest_don_cost),
    ("OppNoOnPlayToTurnEnd", Game::opp_no_on_play),
    ("DrawCards", Game::draw_cards),
    ("MillDeck", Game::mill_deck),
    ("CleanUpTopDeck", Game::clean_up_top_deck),
    ("Heal", Game::heal),
    ("TrashTopLife", Game::trash_top_life),
    ("TrashOppLife", Game::trash_opp_life),
    ("FlipTopLifeUp", Game::flip_life_up),
    ("GainActiveDon", Game::gain_active_don),
    ("GainRestedDon", Game::gain_rested_don),
    ("TakeTopLife", Game::take_top_life),
    ("DealDamage", Game::deal_damage),
    ("TakeBottomLife", Game::take_bottom_life),
    ("TrashTopDeck", Game::trash_top_deck),
    ("CantPlayAnyCharactersToField", Game::lock_character_plays),
    ("TrashSelf", Game::trash_self),
    ("RestSelf", Game::rest_self),
    ("DeploySelf", Game::deploy_self),
    ("DeployCharacter", Game::deploy_character),
    ("AttachRestedDon", Game::attach_rested_don),
    ("BecomeDefenderCharacter", Game::become_defender),
    ("Rest", Game::rest_chosen),
    ("RevealCard", Game::reveal_cards),
    ("Activate", Game::activate_chosen),
    ("CantAttack", Game::stop_attacks),
    ("CantRest", Game::stop_rests),
    ("ChangeCost", Game::change_cost),
    ("ChangeCostToOppEnd", Game::change_cost_to_opp_end),
    ("BuffPower", Game::buff_power),
    ("BuffPowerToOwnersEnd", Game::buff_power_to_owners_end),
    ("BuffPowerToOppEnd", Game::buff_power_to_opp_end),
    ("BuffCombatPower", Game::buff_combat_power),
    ("BuffCombatXPerPrevTargets", Game::buff_combat_x_per_prev_targets),
    ("SetBasePower", Game::set_base_power),
    ("GainBanish", Game::gain_banish),
    ("GainBlockerToOppEnd", Game::gain_blocker_to_opp_end),
    ("LoseBlocker", Game::lose_blocker),
    ("GainRush", Game::gain_rush),
    ("GainUnblockable", Game::gain_unblockable),
    ("GainCanAttackActive", Game::gain_can_attack_active),
    ("GainDoubleAttack", Game::gain_double_attack),
    ("Freeze", Game::freeze),
    ("Silence", Game::silence),
    ("SilenceToOwnersEnd", Game::silence_to_owners_end),
    ("TrashCard", Game::trash_card),
    ("KOCard", Game::ko_card),
    ("KOIfCostXOrLess", Game::ko_if_cost_x_or_less),
    ("SendToHand", Game::send_to_hand),
    ("SendToTopLife", Game::send_to_top_life),
    ("SendToBottomLife", Game::send_to_bottom_life),
    ("SendToDeckBottom", Game::send_to_deck_bottom),
    ("SendToDeckTop", Game::send_to_deck_top),
    ("ForceOpponent", Game::force_opponent),
    ("QueueUpEndOfTurnAction", Game::queue_up_end_of_turn_action),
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

/// The settings that never make a step count as having acted, each with why. A step acts when an
/// effect that is neither a price nor a clean-up did something: it changed a card, a zone, a count,
/// a power, a cost or a keyword, or it looked at at least one card. The first five are settings of
/// [`FLAGS`]; the rest are settings no flag runs by itself.
pub const NEVER_ACTS: &[Never] = &[
    Never { name: "DonTap", reason: "rests DON!!, which is the price of the effect", clear: |e| e.don_tap = 0 },
    Never {
        name: "EndCombat",
        reason: "the battle whose damage a replacement kept ends where the damage waited; the replacement is what acted",
        clear: |e| e.end_combat = false,
    },
    Never {
        name: "OptionalReturnDon",
        reason: "returns DON!! to the DON!! deck as the player picks them, which is the price of the effect",
        clear: |e| e.optional_return_don = false,
    },
    Never { name: "RestSelf", reason: "rests the effect's own card as its price", clear: |e| e.rest_self = false },
    Never {
        name: "DonMinus",
        reason: "returns DON!! to the DON!! deck, which is the price of the effect",
        clear: |e| e.don_minus = 0,
    },
    Never {
        name: "RevealCard",
        reason: "shows cards of the hand, which is the price of the effect and moves nothing",
        clear: |e| e.reveal_card = false,
    },
    Never { name: "TrashSelf", reason: "trashes the effect's own card as its price", clear: |e| e.trash_self = false },
    Never {
        name: "CleanUpTopDeck",
        reason: "empties the look list and moves no card",
        clear: |e| e.clean_up_top_deck = false,
    },
    Never {
        name: "FlipTopLifeUp",
        reason: "turns Life cards face up, which is the price of every card that has it",
        clear: |e| e.flip_top_life_up = 0,
    },
    Never {
        name: "ForcedFaceUp",
        reason: "only changes how SendToTopLife adds a card, and is dead on a card that deploys",
        clear: |e| e.forced_face_up = false,
    },
    Never {
        name: "AddToLifeIsHidden",
        reason: "only keeps the card's name out of the log line of SendToTopLife",
        clear: |e| e.add_to_life_is_hidden = false,
    },
    Never {
        name: "QueueUpEndOfTurnAction",
        reason: "queues an action of the card for the end of the turn; that action is what acts",
        clear: |e| e.queue_up_end_of_turn_action = 0,
    },
    Never {
        name: "ForceOpponent",
        reason: "hands the next steps to the other player and changes nothing itself",
        clear: |e| e.force_opponent = false,
    },
    Never {
        name: "TopDeckToDeckBottom",
        reason: "puts the cards looked at back in an order; the look is what acted",
        clear: |e| e.top_deck_to_deck_bottom = false,
    },
    Never {
        name: "TopDeckToDeckTop",
        reason: "puts the cards looked at back in an order; the look is what acted",
        clear: |e| e.top_deck_to_deck_top = false,
    },
    Never {
        name: "RevealTopDeckToOpponent",
        reason: "only changes who sees the cards another setting looks at",
        clear: |e| e.reveal_top_deck_to_opponent = false,
    },
    Never {
        name: "DeploysRested",
        reason: "only changes how another setting plays a card",
        clear: |e| e.deploys_rested = false,
    },
    Never { name: "Choices", reason: "a choice between buttons changes nothing; its branches are steps of their own", clear: |e| e.choices.clear() },
];

/// The settings of [`FLAGS`] that count when they did something. Every name of [`FLAG_ORDER`] is
/// here or in [`NEVER_ACTS`].
pub const ACTS: &[&str] = &[
    "StartTopDeck",
    "StartTopDeckFromTrash",
    "OppNoOnPlayToTurnEnd",
    "DrawCards",
    "MillDeck",
    "Heal",
    "TrashTopLife",
    "TrashOppLife",
    "GainActiveDon",
    "GainRestedDon",
    "TakeTopLife",
    "DealDamage",
    "TakeBottomLife",
    "TrashTopDeck",
    "CantPlayAnyCharactersToField",
    "DeploySelf",
    "DeployCharacter",
    "AttachRestedDon",
    "BecomeDefenderCharacter",
    "Rest",
    "Activate",
    "CantAttack",
    "CantRest",
    "ChangeCost",
    "ChangeCostToOppEnd",
    "BuffPower",
    "BuffPowerToOwnersEnd",
    "BuffPowerToOppEnd",
    "BuffCombatPower",
    "BuffCombatXPerPrevTargets",
    "SetBasePower",
    "GainBanish",
    "GainBlockerToOppEnd",
    "LoseBlocker",
    "GainRush",
    "GainUnblockable",
    "GainCanAttackActive",
    "GainDoubleAttack",
    "Freeze",
    "Silence",
    "SilenceToOwnersEnd",
    "TrashCard",
    "KOCard",
    "KOIfCostXOrLess",
    "SendToHand",
    "SendToTopLife",
    "SendToBottomLife",
    "SendToDeckBottom",
    "SendToDeckTop",
];

/// A setting that never counts as acting, and why.
pub struct Never {
    pub name: &'static str,
    pub reason: &'static str,
    clear: fn(&mut v3::Effect),
}

/// Whether a step with this effect could ever act: it has a setting other than [`NEVER_ACTS`].
pub fn can_act(effect: &v3::Effect) -> bool {
    let mut rest = effect.clone();
    for never in NEVER_ACTS {
        (never.clear)(&mut rest);
    }
    rest != v3::Effect::default()
}

/// What step `i` of the ability can do that counts as acting: its effect without the settings that
/// are idle there ([`is_idle`]). `immune_to_noncombat` is read from passives only, so in any other
/// ability it does nothing (OP10-074 Pica's replacement has it).
pub fn acting_effect(action: &v3::Action, i: usize) -> v3::Effect {
    let Some(step) = action.steps.get(i) else { return v3::Effect::default() };
    let mut rest = step.effect.clone();
    if !action.proc.passive {
        rest.immune_to_noncombat = false;
        rest.by_text_immune_to_opp_ko = false;
    }
    if is_idle(action, i, "Rest") {
        rest.rest = false;
    }
    if is_idle(action, i, "Activate") {
        rest.activate = false;
    }
    if is_idle(action, i, "MillDeck") {
        rest.mill_deck = 0;
    }
    if is_idle(action, i, "StartTopDeck") {
        rest.start_top_deck = 0;
    }
    if is_idle(action, i, "SendToDeckTop") {
        rest.send_to_deck_top = false;
    }
    if is_idle(action, i, "TakeTopLife") {
        rest.take_top_life = false;
    }
    if is_idle(action, i, "TakeBottomLife") {
        rest.take_bottom_life = false;
    }
    if is_idle(action, i, "TrashTopLife") {
        rest.trash_top_life = false;
    }
    rest
}

/// Whether step `i` of the ability could ever act: [`acting_effect`] has a setting other than
/// [`NEVER_ACTS`].
pub fn step_can_act(action: &v3::Action, i: usize) -> bool {
    can_act(&acting_effect(action, i)) || forced_return(action, i)
}

/// Whether step `i` returns DON!! of the other player's: a "DON!! -N" the owner hands the opponent
/// with `ForceOpponent` (OP02-085, OP14-065, OP16-074) is the effect itself, not a price the owner
/// pays, so it counts as acting.
pub fn forced_return(action: &v3::Action, i: usize) -> bool {
    action.steps.get(i).is_some_and(|s| s.effect.don_minus > 0) && step_seats(action).get(i) == Some(&[false, true])
}

/// For each step of the ability, whether it can run for the ability's owner (`[0]`) and whether it
/// can run for the other player (`[1]`): `ForceOpponent` hands the steps after it to the other
/// player (sim 2609) until the next one hands them back, and a choice goes where its button says.
/// What a step takes from its player (a price in DON!!, cards of a deck) is the owner's only when
/// the owner is the one who runs it.
pub fn step_seats(action: &v3::Action) -> Vec<[bool; 2]> {
    let mut seen = vec![[false; 2]; action.steps.len()];
    let mut todo = vec![(0usize, 0usize)];
    while let Some((i, who)) = todo.pop() {
        let Some(step) = action.steps.get(i) else { continue };
        if std::mem::replace(&mut seen[i][who], true) {
            continue;
        }
        let next = if step.effect.force_opponent { 1 - who } else { who };
        if step.details.end_after_step {
            continue;
        }
        if step.effect.choices.is_empty() {
            todo.push((i + 1, next));
        } else {
            todo.extend(step.effect.offered_choices().map(|(_, c)| (usize::from(c.jump_to_step), next)));
        }
    }
    seen
}

/// How many cards from the hand step `i` trashes as the second part of a price that starts with
/// "DON!! -N" (OP06-062 Judge: "DON!! -1, You may trash 2 cards from your hand:"), and 0 for any
/// other step. The data shows it as a required step with full targets, right after a required
/// "DON!! -N" step with full targets, that trashes the owner's own cards from the hand. All five
/// cards of 1.46b with that shape say "DON!! -N, you may trash N cards from your hand:". Four of
/// them (OP09-072, OP09-078, OP18-070, ST34-004) also carry `HandXOrMore` on the DON!! step, which
/// the sim reads at that step; Judge's data lacks it, so the sim returns its DON!! and stops.
pub fn hand_price(action: &v3::Action, i: usize) -> usize {
    let part = |s: &v3::Step| s.details.required && !s.details.full_targets_required.is_empty();
    let (Some(prev), Some(step)) = (i.checked_sub(1).and_then(|p| action.steps.get(p)), action.steps.get(i)) else {
        return 0;
    };
    let hand = step.targets.first().filter(|t| t.hand_card && t.friendly_only);
    match hand {
        Some(t) if step.effect.trash_card && part(step) && prev.effect.don_minus > 0 && part(prev) => {
            usize::from(t.target_count.max(1))
        }
        _ => 0,
    }
}

/// How many cards from the top of the deck step `i` of the ability trashes as the price of what
/// follows (D025), and 0 when it trashes none or trashes them as the effect itself. The data shows
/// a price in three ways: the step asks "use this?" itself, the step before only asks that (with no
/// effect of its own), or a choice before it jumps to it. A mill with nothing after it on its own
/// path that acts ("Then, you may trash 2 cards from the top of your deck"), or one that ends its
/// branch (`EndAfterStep`: "you trash 3 cards" in EB06-024's choice), isn't a price but the effect,
/// and takes what is there.
pub fn mill_price(action: &v3::Action, i: usize) -> usize {
    let Some(step) = action.steps.get(i) else {
        return 0;
    };
    if step.details.end_after_step {
        return 0;
    }
    let asked = step.details.confirm_action
        || i > 0
            && action.steps[i - 1].details.confirm_action
            && action.steps[i - 1].effect == v3::Effect::default();
    let chosen = action.steps[..i]
        .iter()
        .any(|s| s.effect.offered_choices().any(|(_, c)| usize::from(c.jump_to_step) == i));
    let path_end = action.steps[i + 1..]
        .iter()
        .position(|s| s.details.end_after_step)
        .map_or(action.steps.len(), |end| i + 1 + end + 1);
    let paid_for = (i + 1..path_end).any(|j| step_can_act(action, j));
    if (asked || chosen) && paid_for { usize::from(step.effect.mill_deck) } else { 0 }
}

/// Whether the Life card step `i` adds to the hand is the price of what follows ("You may add 1 card
/// from the top of your Life cards to your hand:"), and not the effect itself ("Then, add 1 card ...").
/// The data shows a price as `mill_price` does: the step asks "use this?", the step before only
/// asks that, or a choice before it jumps to it; and a later step on its own path acts. Taking the
/// card alone proves nothing about the ability (CR 8-3-1: a price is what stands before the colon).
pub fn take_price(action: &v3::Action, i: usize) -> bool {
    let Some(step) = action.steps.get(i) else {
        return false;
    };
    if !(step.effect.take_top_life || step.effect.take_bottom_life) || step.details.end_after_step {
        return false;
    }
    let asked = step.details.confirm_action
        || i > 0
            && action.steps[i - 1].details.confirm_action
            && action.steps[i - 1].effect == v3::Effect::default();
    let chosen = action.steps[..i]
        .iter()
        .any(|s| s.effect.offered_choices().any(|(_, c)| usize::from(c.jump_to_step) == i));
    let path_end = action.steps[i + 1..]
        .iter()
        .position(|s| s.details.end_after_step)
        .map_or(action.steps.len(), |end| i + 1 + end + 1);
    (asked || chosen) && (i + 1..path_end).any(|j| step_can_act(action, j))
}

/// Whether the `TrashTopLife` of step `i` is a price and not what the card does: "You may trash 1 card
/// from the top of your Life cards:" is a step that asks ("use this?", `ConfirmAction`) and is `Required`,
/// then the effect follows (EB03-054, OP08-117); and a replacement's trash is its price ("... instead",
/// ST20-002). Where it stands in a "Then" step (OP15-116, ST13-015) or is an opponent's choice (ST07-010,
/// ST20-005, OP05-099) it is the effect and acts.
pub fn trash_life_is_price(action: &v3::Action, i: usize) -> bool {
    let Some(step) = action.steps.get(i) else {
        return false;
    };
    step.effect.trash_top_life
        && (action.proc.is_replacement() || step.details.required && step.details.confirm_action)
}

/// Whether the `RestSelf` of step `i` is the price of its ability ("You may rest this Character:") and
/// not an effect that comes after others ("..., then rest this Character"). A replacement is a price
/// ("rest this Character instead"). Otherwise the data shows a price by asking before the rest: it is
/// the first step, or a step up to it asks "use this?" (`ConfirmAction`), offers a choice, or is a
/// required price with full targets. Shakuyaku's rest (OP08-046) comes after a step that only reads
/// the opponent's hand, and none of those asks anything. A rest that nothing acts after is no price.
pub fn rest_self_is_price(action: &v3::Action, i: usize) -> bool {
    let asked = i == 0
        || action.steps[..=i].iter().any(|s| {
            s.details.confirm_action || !s.effect.choices.is_empty() || (s.details.required && !s.details.full_targets_required.is_empty())
        });
    action.proc.is_replacement() || asked && (i + 1..action.steps.len()).any(|j| step_can_act(action, j))
}

/// Whether the setting `name` of step `i` is a price there: a Rest of the player's own cards (the
/// other prices, `DonTap` and `RestSelf`, are in [`NEVER_ACTS`]), or a mill that is the price of
/// what follows ([`mill_price`]).
pub fn is_price(action: &v3::Action, i: usize, name: &str) -> bool {
    match name {
        "Rest" => action.steps.get(i).is_some_and(|s| s.targets.first().is_some_and(|t| t.friendly_only)),
        "MillDeck" => mill_price(action, i) > 0,
        "TakeTopLife" | "TakeBottomLife" => take_price(action, i),
        "TrashTopLife" => trash_life_is_price(action, i),
        _ => false,
    }
}

/// Whether every target of step `i` rules out what the step's setting needs, so that the setting
/// finds nothing to do: `Rest` rests a card that is active, `Activate` sets one active that is
/// rested. A target that is `RestedOnly` offers a card `Rest` skips (EB06-012's first step), and an
/// `ActiveOnly` one a card `Activate` has nothing to do for.
fn targets_all(action: &v3::Action, i: usize, never: impl Fn(&v3::Target) -> bool) -> bool {
    action.steps.get(i).is_some_and(|s| !s.targets.is_empty() && s.targets.iter().all(never))
}

/// Whether the setting `name` of step `i` never counts as acting there: a price ([`is_price`]), or
/// the look of a step that only puts the cards looked at back (OP10-039 Twister Star's last step
/// has `StartTopDeck: 5` with `TopDeckToDeckBottom`, and looks at nothing new), or a `Rest` or
/// `Activate` whose targets are all of the kind it skips ([`targets_all`]). The engine's notes of
/// what acted and the tested list's steps to see both read this one rule.
pub fn is_idle(action: &v3::Action, i: usize, name: &str) -> bool {
    match name {
        "StartTopDeck" => action.steps.get(i).is_some_and(|s| puts_back(&s.effect)),
        "Rest" => is_price(action, i, name) || targets_all(action, i, |t| t.rested_only),
        "Activate" => targets_all(action, i, |t| t.active_only),
        // The setting moves only a card of the player's hand: aimed at the look list it moves
        // nothing (OP06-057's step that puts the rest on top of a deck they already lie on).
        "SendToDeckTop" => targets_all(action, i, |t| t.top_deck_card && !t.hand_card),
        _ => is_price(action, i, name),
    }
}

/// Whether the effect puts the cards looked at back in the deck, in an order.
pub fn puts_back(effect: &v3::Effect) -> bool {
    effect.top_deck_to_deck_bottom || effect.top_deck_to_deck_top
}

/// An ability whose effect is its timing: a replacement none of whose steps can act. It counts when
/// it replaced a move.
pub fn effect_is_timing(action: &v3::Action) -> bool {
    action.proc.is_replacement() && !action.steps.is_empty() && !(0..action.steps.len()).any(|i| step_can_act(action, i))
}

/// The step number under which a replacement is noted when it replaced a move, beside the steps
/// that acted. No ability has that many steps.
pub const REPLACED: u8 = u8::MAX;
