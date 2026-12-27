//! What an effect step asks me to do, in words (ruling R25): the prompt line, and the verb on
//! each button that picks a card. They come from the step's printed data, which core gives only
//! to the seat deciding and only when that seat knows the card whose effect it is.

use std::collections::HashMap;
use std::sync::OnceLock;

use optcg_cards::v3::{Effect, Target};
use optcg_cards::{CardDb, CardIdx};
use optcg_core::actions::ButtonKind;
use optcg_core::effects::{EffectStep, ORDER_BASE};
use optcg_core::{DonSpot, Action, Game, Seat, Uid};

/// The center prompt's line for the effect asking me to choose cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepLine {
    pub text: String,
    /// The source card's effect text, when the step's data can't be put in words.
    pub effect_text: Option<String>,
}

/// What a step does to the cards chosen. A step with none of these, or with several, can't be put
/// in words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Deed {
    MakeRoom,
    Play,
    /// Played rested (`DeploysRested`: "from your trash rested").
    PlayRested,
    Trash,
    /// K.O. (an effect's, never a battle's).
    Ko,
    ToHand,
    ToBottom,
    Negate,
    /// Negated and unable to attack, which one effect does together (OP09-093).
    NegateAndStop,
    /// Negated and given power, which one effect does together (OP09-097).
    NegateAndPower(i32),
    CantAttack,
    /// Rested by an effect.
    Rest,
    /// Given a rested DON!! from the cost area.
    GiveRestedDon,
    /// Set active (by an effect).
    Activate,
    /// Stays as it is in its owner's next Refresh Phase.
    Freeze,
    /// May attack the turn it is played.
    Rush,
    /// Given power and kept from becoming active, which one effect does together (EB02-021).
    PowerAndFreeze(i32),
    Power(i32),
    /// Given power until the end of the opponent's next turn (`true`) or End Phase, as the card says.
    PowerToOppEnd(i32, bool),
    BattlePower(i32),
    Cost(i32),
    Unblockable,
    /// Given power and [Unblockable] together (OP07-057).
    PowerAndUnblockable(i32),
    /// Given [Blocker] until the end of the opponent's next End Phase.
    Blocker,
    /// Its base power becomes this during the turn.
    BasePower(i32),
    DoubleAttack,
    /// May also attack the opponent's active Characters during this turn.
    AttackActive,
    Banish,
    /// Shown to the other player from the hand.
    Reveal,
    /// Placed at the top of its owner's deck, from the hand.
    ToTop,
    /// Can't be rested until the end of its owner's next turn.
    CantRest(bool),
    /// Given cost until the end of the opponent's next turn (`true`) or End Phase.
    CostToOppEnd(i32, bool),
    /// Made the card the attack is aimed at.
    Redirect,
    /// Added to the top (`true`) or the bottom of the Life cards of its owner, face up (the second
    /// `true`) or face down.
    ToLife(bool, bool),
    /// Shown from the hand and added to the top of the Life cards, face down (OP10-119).
    RevealToLife,
    /// Set active and given [Blocker] until the end of the opponent's next turn, which one effect
    /// does together (OP10-099).
    ActivateAndBlocker,
    /// Can't activate [Blocker] during this turn.
    LoseBlocker,
    /// Given power until the end of its owner's next turn, whoever gives it.
    PowerToOwnersEnd(i32),
    /// Given this much power during the battle for each card or DON!! the step before chose.
    BattlePowerEach(i32),
}

impl Deed {
    pub(crate) fn of(step: &EffectStep) -> Option<Deed> {
        if step.make_room {
            return Some(Deed::MakeRoom);
        }
        Deed::of_effect(&step.effect, step.next_turn)
    }

    /// What `e` does to the cards chosen, when it does one thing.
    pub(crate) fn of_effect(e: &Effect, next_turn: bool) -> Option<Deed> {
        let negate_and_stop = e.silence_to_owners_end && e.cant_attack;
        let negate_and_power = e.silence && e.buff_power != 0;
        let power_and_unblockable = e.buff_power != 0 && e.gain_unblockable && !e.silence && !e.freeze;
        let mut deeds = [
            (e.deploy_character && !e.deploys_rested, Deed::Play),
            (e.deploy_character && e.deploys_rested, Deed::PlayRested),
            (e.trash_card, Deed::Trash),
            (e.ko_card, Deed::Ko),
            (e.send_to_hand, Deed::ToHand),
            (e.send_to_deck_bottom, Deed::ToBottom),
            (
                e.silence && !negate_and_power || e.silence_to_owners_end && !negate_and_stop,
                Deed::Negate,
            ),
            (negate_and_stop, Deed::NegateAndStop),
            (negate_and_power, Deed::NegateAndPower(e.buff_power)),
            (e.cant_attack && !negate_and_stop, Deed::CantAttack),
            (e.rest, Deed::Rest),
            (e.attach_rested_don, Deed::GiveRestedDon),
            (e.activate && !e.gain_blocker_to_opp_end, Deed::Activate),
            (e.freeze && e.buff_power == 0, Deed::Freeze),
            (e.freeze && e.buff_power != 0, Deed::PowerAndFreeze(e.buff_power)),
            (e.gain_rush, Deed::Rush),
            (e.buff_power != 0 && !negate_and_power && !e.freeze && !power_and_unblockable, Deed::Power(e.buff_power)),
            (power_and_unblockable, Deed::PowerAndUnblockable(e.buff_power)),
            (e.gain_blocker_to_opp_end && !e.activate, Deed::Blocker),
            (e.gain_blocker_to_opp_end && e.activate, Deed::ActivateAndBlocker),
            (e.buff_power_to_opp_end != 0, Deed::PowerToOppEnd(e.buff_power_to_opp_end, next_turn)),
            (e.reveal_card && !e.send_to_top_life, Deed::Reveal),
            (e.reveal_card && e.send_to_top_life, Deed::RevealToLife),
            (e.send_to_top_life && !e.reveal_card, Deed::ToLife(true, e.forced_face_up)),
            (e.send_to_bottom_life, Deed::ToLife(false, e.forced_face_up)),
            (e.set_base_power != 0, Deed::BasePower(e.set_base_power)),
            (
                e.buff_combat_power != 0,
                Deed::BattlePower(e.buff_combat_power),
            ),
            (e.change_cost != 0, Deed::Cost(i32::from(e.change_cost))),
            (e.gain_unblockable && !power_and_unblockable, Deed::Unblockable),
            (e.gain_double_attack, Deed::DoubleAttack),
            (e.gain_can_attack_active, Deed::AttackActive),
            (e.gain_banish, Deed::Banish),
            (e.send_to_deck_top, Deed::ToTop),
            (e.cant_rest, Deed::CantRest(next_turn)),
            (e.change_cost_to_opp_end != 0, Deed::CostToOppEnd(i32::from(e.change_cost_to_opp_end), next_turn)),
            (e.become_defender_character, Deed::Redirect),
            (e.lose_blocker, Deed::LoseBlocker),
            (e.buff_power_to_owners_end != 0, Deed::PowerToOwnersEnd(e.buff_power_to_owners_end)),
            (e.buff_combat_x_per_prev_targets != 0, Deed::BattlePowerEach(e.buff_combat_x_per_prev_targets)),
        ]
        .into_iter()
        .filter_map(|(on, deed)| on.then_some(deed));
        match (deeds.next(), deeds.next()) {
            (Some(deed), None) => Some(deed),
            _ => None,
        }
    }

    /// The button's words for the card named `name`, which lies `from`. Only a card going to
    /// the hand needs to know where it lies.
    fn label(self, name: &str, from: Option<From>) -> Option<String> {
        Some(match self {
            Deed::MakeRoom => format!("Trash {name} to make room"),
            Deed::Play => format!("Play {name}"),
            Deed::PlayRested => format!("Play {name} rested"),
            Deed::Trash => format!("Trash {name}"),
            Deed::Ko => format!("K.O. {name}"),
            Deed::ToHand if from? == From::Field => format!("Return {name} to the hand"),
            Deed::ToHand => format!("Add {name} to your hand"),
            Deed::ToBottom => format!("Place {name} at the bottom of the deck"),
            Deed::Negate if name == IT => "Negate its effects".to_owned(),
            Deed::Negate => format!("Negate {name}'s effects"),
            Deed::NegateAndStop if name == IT => {
                "Negate its effects and stop it from attacking".to_owned()
            }
            Deed::NegateAndStop => format!("Negate {name}'s effects and stop it from attacking"),
            Deed::NegateAndPower(n) if name == IT => {
                format!("Negate its effects and give it {} power", signed(n))
            }
            Deed::NegateAndPower(n) => {
                format!("Negate {name}'s effects and give it {} power", signed(n))
            }
            Deed::CantAttack => format!("Stop {name} from attacking"),
            Deed::Rest => format!("Rest {name}"),
            Deed::GiveRestedDon => format!("Give {name} a rested DON!!"),
            Deed::Activate => format!("Set {name} active"),
            Deed::Freeze => format!("Keep {name} from becoming active"),
            Deed::Rush => format!("Give {name} [Rush]"),
            Deed::PowerAndFreeze(n) if name == IT => {
                format!("Give it {} power and keep it from becoming active", signed(n))
            }
            Deed::PowerAndFreeze(n) => {
                format!("Give {name} {} power and keep it from becoming active", signed(n))
            }
            Deed::Power(n) | Deed::BattlePower(n) => format!("Give {name} {} power", signed(n)),
            Deed::BattlePowerEach(n) => format!("Give {name} {} power for each card chosen in the step before", signed(n)),
            Deed::PowerToOppEnd(n, t) => format!("Give {name} {} power until the end of your opponent's next {}", signed(n), until(t)),
            Deed::Reveal => format!("Reveal {name}"),
            Deed::Cost(n) => format!("Give {name} {} cost", signed(n)),
            Deed::Unblockable => format!("Give {name} [Unblockable]"),
            Deed::PowerAndUnblockable(n) => format!("Give {name} {} power and [Unblockable]", signed(n)),
            Deed::Blocker => format!("Give {name} [Blocker]"),
            Deed::BasePower(n) => format!("Make the base power of {name} {n}"),
            Deed::DoubleAttack => format!("Give {name} [Double Attack]"),
            Deed::AttackActive => format!("Let {name} also attack active Characters during this turn"),
            Deed::Banish => format!("Give {name} [Banish]"),
            Deed::ToTop => format!("Place {name} at the top of your deck"),
            Deed::CantRest(_) => format!("Stop {name} from being rested"),
            Deed::CostToOppEnd(n, t) => format!("Give {name} {} cost until the end of your opponent's next {}", signed(n), until(t)),
            Deed::Redirect if name == IT => "Make it the target of the attack".to_owned(),
            Deed::Redirect => format!("Make {name} the target of the attack"),
            Deed::ToLife(top, up) => format!("Add {name} to the {} of {} Life cards {}", end(top), whose_life(from), facing(up)),
            Deed::RevealToLife => format!("Reveal {name} and add it to the top of your Life cards face down"),
            Deed::ActivateAndBlocker => {
                format!("Set {name} active and give it [Blocker] until the end of your opponent's next turn")
            }
            Deed::LoseBlocker => format!("Stop {name} from activating [Blocker] during this turn"),
            Deed::PowerToOwnersEnd(n) => format!("Give {name} {} power until the end of its owner's next turn", signed(n)),
        })
    }

    /// The prompt line's words for the cards `noun`, which lie `from` (`whence` says where).
    fn phrase(self, noun: &str, from: From, whence: &str, owner: &str) -> String {
        match self {
            Deed::MakeRoom => MAKE_ROOM.to_owned(),
            Deed::Play => format!("play {noun}{whence}"),
            Deed::PlayRested => format!("play {noun}{whence} rested"),
            Deed::Trash => format!("trash {noun}{whence}"),
            Deed::Ko => format!("K.O. {noun}{whence}"),
            Deed::ToHand if from == From::Field => format!("return {noun} to the owner's hand"),
            Deed::ToHand => format!("add {noun} to your hand{whence}"),
            Deed::ToBottom => format!("place {noun} at the bottom of the owner's deck{whence}"),
            Deed::Negate => format!("negate the effects of {noun}"),
            Deed::NegateAndStop => {
                format!("negate the effects of {noun} and stop it from attacking")
            }
            Deed::NegateAndPower(n) => {
                format!("negate the effects of {noun} and give it {} power", signed(n))
            }
            Deed::CantAttack => format!("stop {noun} from attacking"),
            Deed::Rest => format!("rest {noun}{whence}"),
            // "give up to 1 of your Leader or Characters, the same card as in the step before a rested
            // DON!!" (the second DON!! of Brook ST01-011 and the cards with the same two steps) reads as
            // "give a rested DON!! to the card you chose in the step before", with the Leader, the name or
            // the type when the filter has one.
            Deed::GiveRestedDon if noun.ends_with(SAME_CARD) => {
                format!("give a rested DON!! to {}{whence}", chosen_before(noun))
            }
            Deed::GiveRestedDon => format!("give {noun}{whence} a rested DON!!"),
            Deed::Activate => format!("set {noun}{whence} active"),
            Deed::Freeze => format!("keep {noun}{whence} from becoming active in {owner} next Refresh Phase"),
            Deed::Rush => format!("give {noun} [Rush] during this turn"),
            Deed::PowerAndFreeze(n) => format!(
                "give {noun} {} power and keep it from becoming active in {owner} next Refresh Phase",
                signed(n)
            ),
            Deed::Power(n) => format!("give {noun} {} power", signed(n)),
            Deed::PowerToOppEnd(n, t) => {
                format!("give {noun} {} power until the end of your opponent's next {}", signed(n), until(t))
            }
            Deed::Reveal => format!("reveal {noun}{whence} to your opponent"),
            Deed::BattlePower(n) => format!("give {noun} {} power during this battle", signed(n)),
            Deed::BattlePowerEach(n) => {
                format!("give {noun} {} power during this battle for each card chosen in the step before", signed(n))
            }
            Deed::Cost(n) => format!("give {noun} {} cost", signed(n)),
            Deed::Unblockable => format!("give {noun} [Unblockable]"),
            Deed::PowerAndUnblockable(n) => {
                format!("give {noun} {} power and [Unblockable] during this turn", signed(n))
            }
            Deed::Blocker => {
                format!("give [Blocker] to {noun} until the end of your opponent's next End Phase")
            }
            Deed::BasePower(n) => format!("make the base power of {noun} {n} during this turn"),
            Deed::DoubleAttack => format!("give {noun} [Double Attack]"),
            Deed::AttackActive => format!("let {noun}{whence} also attack active Characters during this turn"),
            Deed::Banish => format!("give {noun} [Banish]"),
            Deed::ToTop => format!("place {noun} at the top of your deck{whence}"),
            Deed::CantRest(t) => format!("stop {noun} from being rested until the end of your opponent's next {}", until(t)),
            Deed::CostToOppEnd(n, t) => {
                format!("give {noun} {} cost until the end of your opponent's next {}", signed(n), until(t))
            }
            Deed::Redirect => format!("make {noun} the target of the attack"),
            Deed::ToLife(top, up) => {
                format!("add {noun}{whence} to the {} of {} Life cards {}", end(top), if from == From::Field { owner } else { "your" }, facing(up))
            }
            Deed::RevealToLife => {
                format!("reveal {noun}{whence} to your opponent and add it to the top of your Life cards face down")
            }
            Deed::ActivateAndBlocker => format!(
                "set {noun}{whence} active and give it [Blocker] until the end of your opponent's next turn"
            ),
            Deed::LoseBlocker => format!("stop {noun} from activating [Blocker] during this turn"),
            Deed::PowerToOwnersEnd(n) => {
                format!("give {noun} {} power until the end of the owner's next turn", signed(n))
            }
        }
    }

    /// The send button's words for `cards` ("2 cards"), which lie `from`, picked together.
    fn many(self, cards: &str, from: Option<From>) -> String {
        match self {
            Deed::MakeRoom | Deed::Trash => format!("Trash {cards}"),
            Deed::Play => format!("Play {cards}"),
            Deed::PlayRested => format!("Play {cards} rested"),
            Deed::Ko => format!("K.O. {cards}"),
            Deed::ToHand if from == Some(From::Field) => format!("Return {cards} to the hand"),
            Deed::ToHand => format!("Add {cards} to your hand"),
            Deed::ToBottom => format!("Place {cards} at the bottom of the deck"),
            Deed::Negate => format!("Negate the effects of {cards}"),
            Deed::NegateAndStop => {
                format!("Negate the effects of {cards} and stop them from attacking")
            }
            Deed::NegateAndPower(n) => {
                format!("Negate the effects of {cards} and give them {} power", signed(n))
            }
            Deed::CantAttack => format!("Stop {cards} from attacking"),
            Deed::Rest => format!("Rest {cards}"),
            Deed::GiveRestedDon => format!("Give {cards} a rested DON!!"),
            Deed::Activate => format!("Set {cards} active"),
            Deed::Freeze => format!("Keep {cards} from becoming active"),
            Deed::Rush => format!("Give {cards} [Rush]"),
            Deed::PowerAndFreeze(n) => {
                format!("Give {cards} {} power and keep them from becoming active", signed(n))
            }
            Deed::Power(n) | Deed::BattlePower(n) => format!("Give {cards} {} power", signed(n)),
            Deed::BattlePowerEach(n) => format!("Give {cards} {} power for each card chosen in the step before", signed(n)),
            Deed::PowerToOppEnd(n, t) => format!("Give {cards} {} power until the end of your opponent's next {}", signed(n), until(t)),
            Deed::Reveal => format!("Reveal {cards}"),
            Deed::Cost(n) => format!("Give {cards} {} cost", signed(n)),
            Deed::Unblockable => format!("Give {cards} [Unblockable]"),
            Deed::PowerAndUnblockable(n) => {
                format!("Give {cards} {} power and [Unblockable]", signed(n))
            }
            Deed::Blocker => format!("Give {cards} [Blocker]"),
            Deed::BasePower(n) => format!("Make the base power of {cards} {n}"),
            Deed::DoubleAttack => format!("Give {cards} [Double Attack]"),
            Deed::AttackActive => format!("Let {cards} also attack active Characters during this turn"),
            Deed::Banish => format!("Give {cards} [Banish]"),
            Deed::ToTop => format!("Place {cards} at the top of your deck"),
            Deed::CantRest(_) => format!("Stop {cards} from being rested"),
            Deed::CostToOppEnd(n, t) => {
                format!("Give {cards} {} cost until the end of your opponent's next {}", signed(n), until(t))
            }
            Deed::Redirect => format!("Make {cards} the target of the attack"),
            Deed::ToLife(top, up) => {
                format!("Add {cards} to the {} of {} Life cards {}", end(top), whose_life(from), facing(up))
            }
            Deed::RevealToLife => format!("Reveal {cards} and add them to the top of your Life cards face down"),
            Deed::ActivateAndBlocker => {
                format!("Set {cards} active and give them [Blocker] until the end of your opponent's next turn")
            }
            Deed::LoseBlocker => format!("Stop {cards} from activating [Blocker] during this turn"),
            Deed::PowerToOwnersEnd(n) => {
                format!("Give {cards} {} power until the end of their owner's next turn", signed(n))
            }
        }
    }
}

const SAME_CARD: &str = ", the same card as in the step before";

/// "the Leader you chose in the step before" for the noun "up to 1 of your Leaders, the same card as in
/// the step before"; "the card" when the filter is any Character or Leader, "each of the cards" for more
/// than one.
fn chosen_before(noun: &str) -> String {
    let head = noun.strip_suffix(SAME_CARD).unwrap_or(noun);
    let Some((count, kind)) = head.strip_prefix("up to ").and_then(|h| h.split_once(" of your ")) else {
        return "the card you chose in the step before".to_owned();
    };
    if count != "1" {
        return "each of the cards you chose in the step before".to_owned();
    }
    let kind = match kind {
        "Characters" | "Leader or Characters" => "card",
        // "Leaders" and "... Leader or Characters" in the singular.
        k if k.ends_with("Leaders") || k.ends_with("Characters") => &k[..k.len() - 1],
        k => k,
    };
    format!("the {kind} you chose in the step before")
}

/// "top" or "bottom" of the Life cards.
fn end(top: bool) -> &'static str {
    if top { "top" } else { "bottom" }
}

/// A card of the field goes to the Life cards of its owner, who may be either player; one of the
/// hand, to the player's own.
fn whose_life(from: Option<From>) -> &'static str {
    if from == Some(From::Field) { "its owner's" } else { "your" }
}

fn facing(up: bool) -> &'static str {
    if up { "face up" } else { "face down" }
}

/// The verb on the button that sends the cards chosen in a pop-up window: "Take to hand",
/// "Play". "Choose" when the step does no one thing.
pub(crate) fn verb(step: &EffectStep) -> &'static str {
    match Deed::of(step) {
        Some(Deed::ToHand) => "Take to hand",
        Some(Deed::Play) => "Play",
        Some(Deed::Trash | Deed::MakeRoom) => "Trash",
        Some(Deed::Ko) => "K.O.",
        Some(Deed::ToBottom) => "Place at bottom",
        _ => "Choose",
    }
}

/// The card a button names, when the button sits right under that card.
const IT: &str = "it";

const MAKE_ROOM: &str = "your Character area is full, so trash 1 of your Characters to make room";

/// What a gift to the opponent's turn end is until, as the card says it: "turn" for the cards of
/// `GIFT_UNTIL_NEXT_TURN`, "End Phase" for the others. Both end at the same moment (D036).
fn until(next_turn: bool) -> &'static str {
    if next_turn { "turn" } else { "End Phase" }
}

/// A power change as card text prints it: +2000, −3000.
fn signed(n: i32) -> String {
    if n < 0 {
        format!("\u{2212}{}", -n)
    } else {
        format!("+{n}")
    }
}

/// Where a step's cards lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum From {
    Field,
    /// DON!! cards only: those of a cost area or given to cards.
    Don,
    Hand,
    /// "from your hand or trash": the data has the flags of a hand and of the look list.
    HandOrTrash,
    /// "from your hand or field": the data has the flags of a hand and of a Stage.
    HandOrField,
    Look,
    Trash,
}

impl From {
    pub(crate) fn of(t: &Target) -> Option<From> {
        let field = t.deployed_character || t.leader || t.stage_card;
        let don = t.don_area_card || t.attached_don;
        match (field, t.hand_card, t.top_deck_card, t.trash_card) {
            (false, false, false, false) if don => Some(From::Don),
            (true, false, false, false) => Some(From::Field),
            (false, true, false, false) => Some(From::Hand),
            (false, true, true, false) => Some(From::HandOrTrash),
            (true, true, false, false) => Some(From::HandOrField),
            (false, false, true, false) => Some(From::Look),
            // Also when the cards of the trash are laid out to choose from.
            (false, false, _, true) => Some(From::Trash),
            _ => None,
        }
    }
}

/// "your ", "your opponent's " or "", by the target's side.
fn whose(t: &Target) -> &'static str {
    match (t.friendly_only, t.enemy_only) {
        (true, false) => "your ",
        (false, true) => "your opponent's ",
        _ => "",
    }
}

/// Whose next Refresh Phase a hold lasts to, by the target's side: "your", "your opponent's", or
/// "its owner's" when either side's.
fn refresh_of(t: &Target) -> &'static str {
    match (t.friendly_only, t.enemy_only) {
        (true, false) => "your",
        (false, true) => "your opponent's",
        _ => "its owner's",
    }
}

/// "a, b or c".
fn either(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

/// "a, b and c".
fn all(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

const KINDS: [&str; 4] = ["Leader", "Character", "Event", "Stage"];
const COLORS: [&str; 6] = ["red", "green", "blue", "purple", "black", "yellow"];
/// The sim's attribute numbers (`strikeType`): 0 Strike, 1 Slash, 2 Ranged, 3 Special, 4 Wisdom, 5 none.
const ATTRIBUTES: [&str; 6] = ["Strike", "Slash", "Ranged", "Special", "Wisdom", "None"];

/// A set's category name with its words apart: "BlackbeardPirates" is "Blackbeard Pirates".
fn split_words(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    let mut before: Option<char> = None;
    for c in name.chars() {
        if c.is_uppercase() && before.is_some_and(|b| b.is_lowercase() || b.is_ascii_digit()) {
            out.push(' ');
        }
        out.push(c);
        before = Some(c);
    }
    out
}

/// The official English names of the types, by category number, where the 1.44a card text has one
/// clear name for a number. A set's own category names are the sim's internal ones, which differ
/// ("Original Rock Pirates" for the cards' "Former Rocks Pirates").
const TYPE_NAMES: &str = include_str!("../../../cards/type-names.txt");

fn official_type(category: u16) -> Option<&'static str> {
    static NAMES: OnceLock<HashMap<u16, &'static str>> = OnceLock::new();
    NAMES
        .get_or_init(|| {
            TYPE_NAMES
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| {
                    let (number, name) = l.split_once(' ')?;
                    Some((number.parse().ok()?, name.trim()))
                })
                .collect()
        })
        .get(&category)
        .copied()
}

/// The type a category id stands for. The official name comes first. Then a set with category
/// names says it itself, split into words. Otherwise it is the one type every card of that
/// category has, or, when those cards share several, the one of them the source card's text
/// names. `None` when none of these settles it.
fn type_name(db: &CardDb, category: u16, source_text: &str) -> Option<String> {
    type_name_unprinted(db, category, source_text).map(|name| printed_type(&name))
}

/// The names the sets' category lists give some types, with what the cards print and the texts
/// write in braces. Found by comparing every name `type_name` can write for a category of the
/// 1.46b cards with the braces in `data/card_text*.jsonl` and the types printed on the cards.
/// Fifteen names of the list stand in no text, so they can't be checked (the test
/// `no_type_name_differs_from_the_texts` lists them).
const PRINTED_TYPES: [(&str, &str); 10] = [
    ("Buggys Delivery", "Buggy's Delivery"),
    ("Fish Man", "Fish-Man"),
    ("Smile", "SMILE"),
    ("Galley La Company", "Galley-La Company"),
    ("Germa66", "GERMA 66"),
    ("New Fishman Pirates", "New Fish-Man Pirates"),
    ("Sword", "SWORD"),
    ("Holy Knights Of God", "Holy Knights of God"),
    ("Gran Tesoro", "Grantesoro"),
    ("Shandora Warrior", "Shandian Warrior"),
];

/// `name`, a set's or the board's name of a type, as the cards print it.
fn printed_type(name: &str) -> String {
    PRINTED_TYPES
        .iter()
        .find(|(from, _)| *from == name)
        .map_or_else(|| name.to_owned(), |(_, printed)| (*printed).to_owned())
}

fn type_name_unprinted(db: &CardDb, category: u16, source_text: &str) -> Option<String> {
    if let Some(name) = official_type(category) {
        return Some(name.to_owned());
    }
    if let Some(name) = db.rules().categories.get(&category) {
        return (name != "NONE").then(|| split_words(name));
    }
    let mut shared: Option<Vec<String>> = None;
    for i in 0..db.len() {
        let def = db.def(CardIdx(i as u16));
        let Some(text) = def
            .text
            .as_ref()
            .filter(|_| def.categories.contains(&category))
        else {
            continue;
        };
        shared = Some(match shared {
            None => text.types.clone(),
            Some(s) => s.into_iter().filter(|t| text.types.contains(t)).collect(),
        });
    }
    let shared = shared?;
    if let [one] = shared.as_slice() {
        return Some(one.clone());
    }
    let named: Vec<&String> = shared
        .iter()
        .filter(|t| source_text.contains(t.as_str()))
        .collect();
    match named.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

/// The count at or above which the data means "any number of" (OP13-001's 99, ST16-002's 999).
const ANY_NUMBER: u16 = 99;

/// The cards a step may choose, as card text words them, without where they lie: "up to 1 of
/// your opponent's Characters with a cost of 6 or less", "1 {Cross Guild} type Character card".
/// `None` when a part of the filter can't be put in words.
fn noun(t: &Target, exact: bool, from: From, db: &CardDb, source_text: &str) -> Option<String> {
    let words = counted_noun(t, exact, from, db, source_text)?;
    Some(match words.strip_prefix("any number ") {
        Some(rest) if !rest.starts_with("of ") => format!("any number of {rest}"),
        _ => words,
    })
}

fn counted_noun(t: &Target, exact: bool, from: From, db: &CardDb, source_text: &str) -> Option<String> {
    let n = t.target_count;
    if n == 0 {
        return None;
    }
    let count = if exact {
        n.to_string()
    } else if n >= ANY_NUMBER {
        "any number".to_owned()
    } else {
        format!("up to {n}")
    };
    let types = t
        .only_categories
        .iter()
        .map(|&c| type_name(db, c, source_text).map(|name| format!("{{{name}}}")))
        .collect::<Option<Vec<String>>>()?;
    let colors = t
        .only_colors
        .iter()
        .map(|&c| COLORS.get(usize::from(c)).map(|s| (*s).to_owned()))
        .collect::<Option<Vec<String>>>()?;
    let mut adjectives = String::new();
    if !colors.is_empty() {
        adjectives.push_str(&either(&colors));
        adjectives.push(' ');
    }
    if !types.is_empty() {
        adjectives.push_str(&either(&types));
        adjectives.push_str(" type ");
    }
    let kinds = t
        .only_types
        .iter()
        .map(|&k| KINDS.get(usize::from(k)).map(|s| (*s).to_owned()))
        .collect::<Option<Vec<String>>>()?;
    let plural = n != 1;
    let mut with = Vec::new();
    if t.no_duplicate_names {
        with.push("different card names".to_owned());
    }
    if t.cost_or_less > 0 && t.cost_or_less == t.cost_or_more {
        with.push(format!("a cost of {}", t.cost_or_less));
    }
    let same_cost = t.cost_or_less > 0 && t.cost_or_less == t.cost_or_more;
    for (n, words) in [
        (if same_cost { 0 } else { t.cost_or_less }, "a cost of {} or less"),
        (if same_cost { 0 } else { t.cost_or_more }, "a cost of {} or more"),
        (t.original_cost_or_less, "a base cost of {} or less"),
        (t.original_cost_or_more, "a base cost of {} or more"),
        (t.combined_cost_x_or_less, "a total cost of {} or less"),
    ] {
        if n > 0 {
            with.push(words.replace("{}", &n.to_string()));
        }
    }
    if t.cost_zero {
        with.push("a cost of 0".to_owned());
    }
    if t.power_x_or_less > 0 && t.power_x_or_less == t.power_x_or_more {
        with.push(format!("{} power", t.power_x_or_less));
    } else {
        if t.power_x_or_less > 0 {
            with.push(format!("{} power or less", t.power_x_or_less));
        }
        if t.power_x_or_more > 0 {
            with.push(format!("{} power or more", t.power_x_or_more));
        }
    }
    if t.original_power_x_or_less > 0 && t.original_power_x_or_less == t.original_power_x_or_more {
        with.push(format!("{} base power", t.original_power_x_or_less));
    } else {
        if t.original_power_x_or_less > 0 {
            with.push(format!("{} base power or less", t.original_power_x_or_less));
        }
        if t.original_power_x_or_more > 0 {
            with.push(format!("{} base power or more", t.original_power_x_or_more));
        }
    }
    if t.has_trigger {
        with.push("a [Trigger]".to_owned());
    }
    if t.cost_don_or_less {
        with.push("a cost equal to or less than the number of DON!! cards on your field".to_owned());
    }
    if t.has_blocker {
        with.push("[Blocker]".to_owned());
    }
    if t.power_zero {
        with.push("0 power or less".to_owned());
    }
    if t.by_text_power_is_zero {
        with.push("0 power".to_owned());
    }
    if !t.only_strike_types.is_empty() {
        let attributes: Vec<String> =
            t.only_strike_types.iter().map(|&a| format!("<{}>", ATTRIBUTES.get(usize::from(a)).copied().unwrap_or("None"))).collect();
        with.push(format!("the {} attribute", either(&attributes)));
    }
    let with_clause = if with.is_empty() {
        String::new()
    } else {
        format!(" with {}", all(&with))
    };
    // Characters or DON!! in one step: a cost binds the cards, not the DON!!.
    let mut with_placed = false;
    let head = if from == From::Don {
        let side = whose(t);
        let s = if plural || !side.is_empty() { "s" } else { "" };
        let state = match (t.active_only, t.rested_only) {
            (true, _) => "active ",
            (_, true) => "rested ",
            _ => "",
        };
        if side.is_empty() {
            format!("{count} {state}DON!! card{s}")
        } else {
            format!("{count} of {side}{state}DON!! card{s}")
        }
    } else if from == From::Field {
        let side = whose(t);
        let state = match (t.active_only, t.rested_only) {
            (true, _) => "active ",
            (_, true) => "rested ",
            _ => "",
        };
        let cards: Vec<String> = [
            (t.leader, "Leader"),
            (t.deployed_character, "Character"),
            (t.stage_card, "Stage"),
        ]
        .into_iter()
        .filter(|&(on, _)| on)
        .map(|(_, word)| word.to_owned())
        .collect();
        if t.don_area_card && !cards.is_empty() && t.only_names.is_empty() && kinds.is_empty() {
            // "up to 1 of your opponent's active Characters with a cost of 6 or less or DON!!
            // cards": the cost is the cards', so it stays with them.
            let many = plural || !side.is_empty();
            let s = if many { "s" } else { "" };
            let mut cards: Vec<String> = cards.iter().map(|c| format!("{c}{s}")).collect();
            with_placed = true;
            let prefix = if side.is_empty() {
                format!("{count} {state}")
            } else {
                format!("{count} of {side}{state}")
            };
            if with_clause.is_empty() {
                // "Leaders, Characters, Stages or DON!! cards"
                cards.push(format!("DON!! card{s}"));
                format!("{prefix}{adjectives}{}", either(&cards))
            } else {
                format!("{prefix}{adjectives}{}{with_clause} or DON!! card{s}", either(&cards))
            }
        } else {
            let named = !t.only_names.is_empty() && kinds.is_empty();
            let kinds = if !t.only_names.is_empty() {
                let names = either(
                    &t.only_names
                        .iter()
                        .map(|n| format!("[{n}]"))
                        .collect::<Vec<_>>(),
                );
                // "[Monkey D. Luffy] Characters": there is a Leader of that name too.
                if named { names } else { format!("{names} {}", either(&kinds)) }
            } else if !kinds.is_empty() {
                either(&kinds)
            } else {
                let mut parts = cards;
                if t.don_area_card {
                    parts.push("DON!! card".to_owned());
                }
                if parts.is_empty() {
                    parts.push("Character".to_owned());
                }
                either(&parts)
            };
            let s = if !named && (plural || !side.is_empty()) {
                "s"
            } else {
                ""
            };
            if t.by_text_categories_leader_only && t.leader && t.deployed_character && !t.only_categories.is_empty() && t.only_names.is_empty() {
                // "your {Straw Hat Crew} type Leader or your Characters": the type is the Leader's alone.
                format!("{count} of {side}{state}{adjectives}Leader or {side}{state}Characters")
            } else if side.is_empty() {
                format!("{count} {state}{adjectives}{kinds}{s}")
            } else {
                format!("{count} of {side}{state}{adjectives}{kinds}{s}")
            }
        }
    } else if !t.only_names.is_empty() {
        let names: Vec<String> = t.only_names.iter().map(|n| format!("[{n}]")).collect();
        let kind = if kinds.is_empty() { String::new() } else { format!("{} ", either(&kinds)) };
        format!("{count} {adjectives}{kind}{}", either(&names))
    } else {
        let kind = if kinds.is_empty() {
            String::new()
        } else {
            format!("{} ", either(&kinds))
        };
        let s = if plural { "s" } else { "" };
        format!("{count} {adjectives}{kind}card{s}")
    };
    let mut out = head;
    // OP11-022 Shirahoshi: "{Neptunian} type Character card or [Megalo] with a cost equal to or less than the number of
    // DON!! cards on your field": the print puts the name before the bound.
    let names_first = t.cost_don_or_less && !t.name_overrides.is_empty();
    if names_first {
        let names: Vec<String> = t.name_overrides.iter().map(|n| format!("[{n}]")).collect();
        out.push_str(&format!(" or {}", either(&names)));
    }
    if !with_placed {
        out.push_str(&with_clause);
    }
    if !t.not_names.is_empty() {
        let names: Vec<String> = t.not_names.iter().map(|n| format!("[{n}]")).collect();
        out.push_str(&format!(" other than {}", either(&names)));
    }
    if t.not_self {
        out.push_str(" other than this card");
    }
    if !t.name_overrides.is_empty() && !names_first {
        let names: Vec<String> = t.name_overrides.iter().map(|n| format!("[{n}]")).collect();
        out.push_str(&format!(" or {}", either(&names)));
    }
    if t.require_previous_targets {
        out.push_str(SAME_CARD);
    }
    Some(out)
}

/// " from your hand", " from the cards you're looking at", and so on; nothing for the field.
fn whence(t: &Target, from: From) -> Option<String> {
    Some(match from {
        From::Field | From::Don => String::new(),
        From::Look => " from the cards you're looking at".to_owned(),
        From::Hand | From::Trash | From::HandOrTrash | From::HandOrField => {
            // A hand, or a hand or trash, with no side is the chooser's own.
            let side = match (whose(t), from) {
                ("", From::Hand | From::HandOrTrash | From::HandOrField) => "your ",
                ("", _) => return None,
                (side, _) => side,
            };
            let area = match from {
                From::Hand => "hand",
                From::Trash => "trash",
                From::HandOrField => "hand or field",
                _ => "hand or trash",
            };
            format!(" from {side}{area}")
        }
    })
}

/// The line for the effect asking `me` to choose cards, while it asks. It names the effect's card
/// and the step's number, then what this choice does. When the data can't be put in words, it
/// says "choose" and carries the card's effect text.
pub fn step_line(game: &Game, me: Seat) -> Option<StepLine> {
    let step = game.effect_step(me)?;
    let source = game.resolving_for(me)?;
    let db = game.db();
    let def = db.def(game.card(source).card);
    let effect_text = def.text.as_ref().map_or("", |t| t.effect.as_str());
    let head = if step.steps > 1 {
        format!(
            "{}'s effect, step {} of {}",
            def.name, step.number, step.steps
        )
    } else {
        format!("{}'s effect", def.name)
    };
    // The step before, which may have laid out the trash cards this step picks from.
    let before = game.effect().and_then(|e| {
        let steps = &def.actions.get(usize::from(e.action))?.steps;
        laid_out_by(steps, usize::from(e.step))
    });
    // "the card you chose in the step before" when the step before chose none: the board says so
    // and doesn't pretend there is a card (the sim asks it all the same, with "Done choosing" alone).
    if step.target.require_previous_targets && step.picked == 0 && game.effect().is_some_and(|e| e.targets.is_empty()) {
        return Some(StepLine {
            text: format!("{head}: you chose no card in the step before, so there is nothing to choose here."),
            effect_text: None,
        });
    }
    Some(question(db, &step, &head, effect_text, before))
}

/// The step that laid out the trash cards step `at` picks from, or else the step right before it:
/// OP14-104's pick comes after a step that only checks that the look found something.
fn laid_out_by(steps: &[optcg_cards::v3::Step], at: usize) -> Option<&optcg_cards::v3::Step> {
    for s in steps[..at.min(steps.len())].iter().rev() {
        if s.effect.start_top_deck_from_trash {
            return Some(s);
        }
        if s.effect.start_top_deck > 0 {
            break;
        }
    }
    at.checked_sub(1).and_then(|k| steps.get(k))
}

/// The words of what `step` asks for ("play up to 1 Character card with a cost of 2 or less from
/// your trash"), `None` when the data can't be put in words.
pub(crate) fn asked_words(
    db: &CardDb,
    step: &EffectStep,
    effect_text: &str,
    before: Option<&optcg_cards::v3::Step>,
) -> Option<String> {
    let t = &step.target;
    // Cards picked from the cards laid out from the trash take the kind and the filters of the
    // step that laid them out: "play up to 1 Character card with a cost of 2 or less from your
    // trash".
    let laid_out;
    let t = match before.filter(|b| b.effect.start_top_deck_from_trash && t.top_deck_card && !t.hand_card) {
        Some(b) => {
            // The filters of this step's own target, and what the step before asked of the trash
            // where this step has none.
            let earlier = b.targets.first().cloned().unwrap_or_default();
            let mut from_trash = t.clone();
            let blank = Target::default();
            macro_rules! inherit {
                ($($field:ident),*) => {$(
                    if from_trash.$field == blank.$field {
                        from_trash.$field = earlier.$field.clone();
                    }
                )*};
            }
            inherit!(
                cost_or_less, cost_or_more, cost_zero, original_cost_or_less, original_cost_or_more, combined_cost_x_or_less,
                only_categories, only_colors, only_names, not_names, only_types, power_x_or_less,
                power_x_or_more, original_power_x_or_less, original_power_x_or_more, has_trigger, not_self, name_overrides
            );
            from_trash.friendly_only = true;
            from_trash.enemy_only = false;
            from_trash.trash_card = true;
            from_trash.top_deck_card = false;
            laid_out = from_trash;
            &laid_out
        }
        None => t,
    };
    // A card another description of the slot lets the player take too, named first as the print does (ST32-001: "your
    // <Slash> attribute Leader or 1 of your DON!! cards").
    let others: String = step.target_overrides.iter().filter_map(override_noun).map(|o| format!("{o} or ")).collect();
    let words = Deed::of(step).and_then(|deed| {
        if deed == Deed::MakeRoom {
            return Some(MAKE_ROOM.to_owned());
        }
        let from = From::of(t)?;
        let noun = format!("{others}{}", noun(t, step.exact, from, db, effect_text)?);
        Some(deed.phrase(&noun, from, &whence(t, from)?, refresh_of(t)))
    });
    // A step whose deed isn't one thing still says which cards it asks for.
    words.or_else(|| {
        let from = From::of(t)?;
        let noun = noun(t, step.exact, from, db, effect_text)?;
        Some(format!("choose {noun}{}", whence(t, from)?))
    })
}

/// The words of a `targetOverrides` entry that names the player's own Leader ("your <Slash> Leader"), the only kind a
/// built card has.
fn override_noun(o: &Target) -> Option<String> {
    if !(o.leader && o.friendly_only) {
        return None;
    }
    let attributes: Vec<String> =
        o.only_strike_types.iter().map(|&a| format!("<{}> ", ATTRIBUTES.get(usize::from(a)).copied().unwrap_or("None"))).collect();
    let active = if o.active_only { "active " } else { "" };
    Some(format!("your {active}{}Leader", attributes.concat()))
}

/// The line of `step`, whose effect's card says `effect_text`, under `head`; `before` is the step
/// before it in the card's data. Nothing of the game is read, so every card's questions can be
/// looked at without playing it.
pub fn question(
    db: &CardDb,
    step: &EffectStep,
    head: &str,
    effect_text: &str,
    before: Option<&optcg_cards::v3::Step>,
) -> StepLine {
    let t = &step.target;
    // A step that takes two or more DON!! or cards, DON!! among them, says how many are left.
    let asked = step.picked + step.left;
    let left = {
        let don = step.effect.don_minus > 0 || t.don_area_card || t.attached_don;
        // Also when the price names more than there are DON!! to return.
        let short = step.effect.don_minus > 0 && asked < usize::from(step.effect.don_minus);
        if don && (asked >= 2 || short) && asked < usize::from(ANY_NUMBER) {
            format!(" {}\u{a0}left.", step.left)
        } else {
            String::new()
        }
    };
    if step.effect.optional_return_don {
        // "You may return 1 or more DON!! cards": after the first, as many more as the player likes.
        return StepLine {
            text: format!("{head}: choose as many more DON!! as you like to return to your DON!! deck, then press Done."),
            effect_text: None,
        };
    }
    if step.effect.don_minus > 0 {
        let which = if t.attached_don && !t.don_area_card {
            " given to your cards"
        } else if t.active_only {
            " active"
        } else {
            ""
        };
        let (before, after) = if which == " active" { (which, "") } else { ("", which) };
        return StepLine {
            text: format!("{head}: choose {asked}{before} DON!!{after} to return to your DON!! deck.{left}"),
            effect_text: None,
        };
    }
    let words = asked_words(db, step, effect_text, before);
    match words {
        // Which cards of a trash laid out may be taken was said by the step before, so the text stays.
        Some(words) => StepLine {
            text: format!("{head}: {words}.{left}"),
            effect_text: (t.top_deck_card && t.trash_card && !effect_text.is_empty()).then(|| effect_text.to_owned()),
        },
        None => {
            let n = t.target_count;
            let count = if step.exact {
                n.to_string()
            } else if n >= ANY_NUMBER {
                "any number of".to_owned()
            } else {
                format!("up to {n}")
            };
            let s = if n == 1 { "" } else { "s" };
            StepLine {
                text: format!("{head}: choose {count} card{s}.{left}"),
                effect_text: (!effect_text.is_empty()).then(|| effect_text.to_owned()),
            }
        }
    }
}

/// A step of mine that picks two or more cards (ruling R39): the board selects its cards and
/// sends them with one button.
#[derive(Clone, Debug, PartialEq)]
pub struct ManyPicks {
    /// The cards the step offers now, in the engine's order.
    pub cards: Vec<Uid>,
    /// The most cards it takes now: its count, or fewer when fewer can be picked one after
    /// another.
    pub most: usize,
    /// It takes exactly `most`. Otherwise it takes 1 to `most`, and its "Done choosing" ends it
    /// with none.
    pub exact: bool,
    deed: Option<Deed>,
    from: Option<From>,
}

impl ManyPicks {
    /// Whether `n` selected cards can be sent.
    pub fn takes(&self, n: usize) -> bool {
        if self.exact {
            n == self.most
        } else {
            (1..=self.most).contains(&n)
        }
    }

    /// The send button's words with `selected` cards selected: "Trash 2 cards". An up-to step
    /// with none selected says how many it takes: "Trash up to 2 cards".
    pub fn button(&self, selected: usize) -> String {
        let (n, count) = match (self.exact, selected) {
            (false, 0) => (self.most, format!("up to {}", self.most)),
            (false, n) => (n, n.to_string()),
            (true, _) => (self.most, self.most.to_string()),
        };
        let cards = format!("{count} card{}", if n == 1 { "" } else { "s" });
        match self.deed {
            Some(deed) => deed.many(&cards, self.from),
            None => format!("Choose {cards}"),
        }
    }
}

/// Which step asks `me`: its card, its place in the effect and the cards it targets. A pick that
/// leaves the same key asking leaves the same step asking.
#[derive(PartialEq)]
pub(crate) struct StepKey {
    source: Uid,
    number: usize,
    steps: usize,
    target: Target,
}

pub(crate) fn step_key(game: &Game, me: Seat) -> Option<StepKey> {
    let step = game.effect_step(me)?;
    Some(StepKey {
        source: game.resolving_for(me)?,
        number: step.number,
        steps: step.steps,
        target: step.target,
    })
}

/// The card an option picks, when it picks a card and not which effect resolves first.
pub(crate) fn card_pick(a: &Action) -> Option<Uid> {
    match *a {
        Action::Pick(uid) if uid < ORDER_BASE => Some(uid),
        _ => None,
    }
}

/// `me`'s step when it picks two or more cards. Its count comes from the step's data, cut to as
/// many cards as can be picked one after another on a copy of the game, the first card offered
/// each time; so a step part done, or with fewer cards than its count, takes what it can.
pub fn many_picks(game: &Game, me: Seat) -> Option<ManyPicks> {
    let step = game.effect_step(me)?;
    let count = usize::from(step.target.target_count);
    // Characters or DON!! in one step are picked one at a time: a DON!! is a click that plays.
    if step.make_room || count < 2 || step.target.don_area_card || step.target.attached_don {
        return None;
    }
    let key = step_key(game, me)?;
    let mut trial = game.clone();
    let mut most = 0;
    while most < count && step_key(&trial, me).as_ref() == Some(&key) {
        let Some(pick) = trial
            .decision()
            .options
            .iter()
            .copied()
            .find(|a| card_pick(a).is_some())
        else {
            break;
        };
        if trial.apply(&pick).is_err() {
            break;
        }
        most += 1;
    }
    (most >= 2).then(|| ManyPicks {
        cards: game
            .decision()
            .options
            .iter()
            .filter_map(card_pick)
            .collect(),
        most,
        exact: step.exact,
        deed: Deed::of(&step),
        from: From::of(&step.target),
    })
}

/// The words of a choice the bot made, which are written from its side ("Add Kyo to your hand",
/// "Your opponent trashes 1 card from their hand"), as Zach reads them in the log: its own things are
/// "its", and Zach's are "your" ("Add Kyo to its hand", "You trash 1 card from your hand").
pub fn bot_side(label: &str) -> String {
    // Zach's things are marked first, so that the bot's "your" can't be mistaken for them.
    const ZACHS: char = '\u{1}';
    const ZACHS_AT_START: char = '\u{2}';
    let mut words = label.to_owned();
    // "Your opponent places 3 cards from their trash": Zach is the subject, and "their" is his.
    let zach_acts = words.contains("Your opponent ") && !words.contains("Your opponent's");
    if let Some(at) = words.find("Your opponent ") {
        let verb_at = at + "Your opponent ".len();
        let verb_end = words[verb_at..].find(' ').map_or(words.len(), |n| verb_at + n);
        let verb = &words[verb_at..verb_end];
        let base = if ["shes", "ches", "sses", "xes"].iter().any(|e| verb.ends_with(e)) {
            &verb[..verb.len() - 2]
        } else {
            verb.strip_suffix('s').unwrap_or(verb)
        };
        words = format!("{}You {base}{}", &words[..at], &words[verb_end..]);
    }
    if zach_acts {
        words = words.replace("their", &ZACHS.to_string());
    }
    // "of your opponent's" with no noun after it is "of yours".
    if let Some(stem) = words.strip_suffix("your opponent's") {
        words = format!("{stem}yours");
    }
    words = words.replace("your opponent's", &ZACHS.to_string());
    words = words.replace("Your opponent's", &ZACHS_AT_START.to_string());
    // What is left of "your" is the bot's own: after a preposition, or at the start.
    for before in ["to", "of", "from", "on", "in", "into", "with", "for"] {
        words = words.replace(&format!("{before} your "), &format!("{before} its "));
    }
    if let Some(rest) = words.strip_prefix("Your ") {
        words = format!("Its {rest}");
    }
    words.replace(ZACHS, "your").replace(ZACHS_AT_START, "Your")
}

/// The words on a button: `label` names the card it acts on, and `short` stands under that card,
/// so it says "it" instead: "Add Kyo to your hand", "Add it to your hand".
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub label: String,
    pub short: String,
}

/// The words on the button of `action` for `seat`, whose engine label is `engine`: "Mulligan"
/// for the redraw, and the step's verb for a card an effect lets `seat` choose, named when `seat`
/// knows it. Anything else keeps the engine's words.
pub(crate) fn words(game: &Game, seat: Seat, action: &Action, engine: &str) -> Words {
    let same = |label: String| Words {
        short: label.clone(),
        label,
    };
    match *action {
        Action::Button {
            kind: ButtonKind::StartingHandMulligan,
            ..
        } => same("Mulligan".to_owned()),
        Action::Pick(uid) if uid < ORDER_BASE && game.card(uid).known[seat.index()].identity => {
            let name = &game.db().def(game.card(uid).card).name;
            let step = game.effect_step(seat);
            let say = |name: &str| {
                step.as_ref()
                    .and_then(|s| Deed::of(s)?.label(name, From::of(&s.target)))
            };
            match (say(name), say(IT)) {
                (Some(label), Some(short)) => Words { label, short },
                _ if engine == format!("Choose {name}") => Words {
                    label: engine.to_owned(),
                    short: "Choose it".to_owned(),
                },
                _ => same(engine.to_owned()),
            }
        }
        Action::Button {
            kind: ButtonKind::V3Choice,
            choice,
        } => same(life_choice(game, choice).or_else(|| max_don(game, choice, engine)).unwrap_or_else(|| plain_choice(engine))),
        Action::PickDon(spot) => same(don_words(game, seat, spot)),
        _ => same(engine.to_owned()),
    }
}

/// The words of a DON!! pick: what the effect does to one DON!! of that kind. "Return an active
/// DON!! to your DON!! deck", "Rest an active DON!! of your opponent's", "Set a rested DON!!
/// active", "Keep a rested DON!! of your opponent's from becoming active".
fn don_words(game: &Game, seat: Seat, spot: DonSpot) -> String {
    let side = |s: Seat| if s == seat { "" } else { " of your opponent's" };
    let (kind, owner) = match spot {
        DonSpot::Active { seat: s, held: false } => ("an active DON!!".to_owned(), side(s)),
        DonSpot::Active { seat: s, held: true } => {
            ("an active DON!! that stays as it is next turn".to_owned(), side(s))
        }
        DonSpot::Rested { seat: s, held: false } => ("a rested DON!!".to_owned(), side(s)),
        DonSpot::Rested { seat: s, held: true } => {
            ("a rested DON!! that stays rested next turn".to_owned(), side(s))
        }
        DonSpot::Given(uid) => {
            let name = &game.db().def(game.card(uid).card).name;
            let owner = if game.card(uid).owner == seat { "" } else { " of your opponent's" };
            (format!("a DON!! given to {name}"), owner)
        }
    };
    let effect = game.effect_step(seat).map(|s| s.effect);
    let e = effect.as_ref();
    if e.is_some_and(|e| e.don_minus > 0 || e.optional_return_don) {
        format!("Return {kind}{owner} to your DON!! deck")
    } else if e.is_some_and(|e| e.rest) {
        format!("Rest {kind}{owner}")
    } else if e.is_some_and(|e| e.activate) {
        format!("Set {kind}{owner} active")
    } else if e.is_some_and(|e| e.freeze) {
        format!("Keep {kind}{owner} from becoming active")
    } else {
        format!("Choose {kind}{owner}")
    }
}

/// "active DON!!", "rested DON!!" or "DON!! given to Buggy": the kind of DON!! a pick names.
pub(crate) fn don_kind(game: &Game, spot: DonSpot) -> String {
    match spot {
        DonSpot::Active { .. } => "active DON!!".to_owned(),
        DonSpot::Rested { .. } => "rested DON!!".to_owned(),
        DonSpot::Given(uid) => {
            format!("DON!! given to {}", game.db().def(game.card(uid).card).name)
        }
    }
}

/// The log line of a DON!! pick of `actor`'s that is not a price, for `viewer`: the bot's own
/// words from Zach's side, so "your" is always `viewer`'s and the bot's DON!! are "its".
pub(crate) fn don_choice_line(game: &Game, viewer: Seat, actor: Seat, spot: DonSpot) -> String {
    let owner = match spot {
        DonSpot::Active { seat, .. } | DonSpot::Rested { seat, .. } => seat,
        DonSpot::Given(uid) => game.card(uid).owner,
    };
    let whose = if owner == viewer { "your" } else { "its" };
    let kind = don_kind(game, spot);
    let effect = game.effect_step(actor).map(|s| s.effect);
    let e = effect.as_ref();
    if e.is_some_and(|e| e.rest) {
        format!("Rest one of {whose} {kind}")
    } else if e.is_some_and(|e| e.activate) {
        format!("Set one of {whose} rested DON!! active")
    } else if e.is_some_and(|e| e.freeze) {
        format!("Keep one of {whose} rested DON!! from becoming active")
    } else {
        format!("Choose one of {whose} {kind}")
    }
}

/// A branch button that the card data names by the sim's `ButtonChoiceType`, in words (ruling
/// R41): "Choose ButtonChoiceType.ConfirmRevealedCard" is "Confirm the reveal". The keys of the
/// effects that choose (`Choice.GainDouble`, `Choice.1RestedDon`, `Choice.Rest6`, ...) say what the
/// choice does. Other labels stay as they are.
fn plain_choice(engine: &str) -> String {
    if let Some(name) = engine.strip_prefix("Choose Choice.") {
        return choice_words(name).unwrap_or(engine).to_owned();
    }
    let Some(name) = engine.strip_prefix("Choose ButtonChoiceType.") else {
        return engine.to_owned();
    };
    type_words(name).map_or_else(|| spaced(name), str::to_owned)
}

/// `Choice.MaxDon` ("add 4 DON!!"): rested where the step it jumps to adds them rested (EB05-033), active where it
/// adds them active.
fn max_don(game: &Game, choice: i8, engine: &str) -> Option<String> {
    if !engine.ends_with("Choice.MaxDon") {
        return None;
    }
    let at = game.effect()?;
    let def = game.db().def(game.card(at.card).card);
    let steps = &def.actions.get(usize::from(at.action))?.steps;
    let target = usize::from(steps.get(usize::from(at.step))?.effect.choices.get(usize::try_from(choice).ok()?)?.jump_to_step);
    let e = &steps.get(target)?.effect;
    let n = e.gain_rested_don.max(e.gain_active_don);
    Some(if e.gain_active_don > 0 { format!("Add {n} DON!! and set them active") } else { format!("Add {n} DON!! and rest them") })
}

/// A button whose branch adds a card to the top or the bottom of the Life cards ("MoveToTop" and
/// "MoveToBottom" mean the deck on other cards): the words of the step it jumps to.
fn life_choice(game: &Game, choice: i8) -> Option<String> {
    let at = game.effect()?;
    let def = game.db().def(game.card(at.card).card);
    let steps = &def.actions.get(usize::from(at.action))?.steps;
    let target = usize::from(steps.get(usize::from(at.step))?.effect.choices.get(usize::try_from(choice).ok()?)?.jump_to_step);
    let e = &steps.get(target)?.effect;
    if e.trash_opp_life > 0 {
        return Some("Trash 1 card from the top of your opponent's Life cards".to_owned());
    }
    let (top, up) = match (e.send_to_top_life, e.send_to_bottom_life) {
        (true, false) => (true, e.forced_face_up),
        (false, true) => (false, e.forced_face_up),
        _ => return None,
    };
    let from = steps.get(target)?.targets.first().and_then(From::of).or_else(|| {
        // The target copies the one before it.
        steps.iter().take(target).rev().find_map(|s| s.targets.first().and_then(From::of))
    });
    Some(format!("Add it to the {} of {} Life cards {}", end(top), whose_life(from), facing(up)))
}

/// The words of one `ButtonChoiceType.<name>` key. `None` for a key no card of the test board uses.
fn type_words(name: &str) -> Option<&'static str> {
    Some(match name {
        "ConfirmRevealedCard" => "Confirm the reveal",
        "TakeTopLife" => "Take the top Life card",
        "TakeBottomLife" => "Take the bottom Life card",
        "TopDeckToTop" => "Place them on top of the deck",
        "TopDeckToBottom" => "Place them at the bottom of the deck",
        "Mill" => "Trash from the top of the deck",
        "BrookTrash" => "Trash a Character with a cost of 4 or less",
        "BrookReturn" => "Your opponent places 3 cards from their trash at the bottom of their deck",
        "OppDraw2Cards" => "Draw 2 cards",
        "Cancel" => "Don't use it",
        "Draw1Card" => "Draw 1 card",
        "Draw2Cards" => "Draw 2 cards",
        "MoveToTop" => "Place them on top of the deck",
        "MoveToBottom" => "Place them at the bottom of the deck",
        "PeronaCost" => "Give a Character -3 cost",
        "PeronaTrash" => "Your opponent trashes 1 card from their hand",
        "Gain1Life" => "Add 1 card from the top of your deck to your Life",
        "Gain2Life" => "Add 2 cards from the top of your deck to your Life",
        // OP06-116 Reject's two modes (held back: its data does more than its print).
        "RejectKO" => "K.O. up to 1 of your opponent's Characters with a cost of 5 or less",
        "RejectDamage" => "Deal 1 damage to your opponent's Leader, then add 1 card from the top of your Life cards to your hand",
        "TakeNoLife" => "Don't add a Life card to your hand",
        "AddTopLife" => "Add it to the top of your Life cards face up",
        "AddBottomLife" => "Add it to the bottom of your Life cards face up",
        "ForcedTrashLife" => "Trash 1 card from the top of your Life cards",
        "ForcedGrantLife" => "Let the other player add 1 card from the top of the deck to the Life cards",
        "ForcedAllowNerf" => "Don't trash it, and let the other player give a Leader or Character -2000 power",
        "TrashTopLife" => "Trash 1 card from the top of your Life cards",
        "Deploy" => "Play it",
        _ => return None,
    })
}

/// The words of one `Choice.<name>` key. `None` for a key no card of the test board uses.
fn choice_words(name: &str) -> Option<&'static str> {
    Some(match name {
        "GainDouble" => "Gain [Double Attack]",
        "GainBanish" => "Gain [Banish]",
        "GainBlocker" => "Gain [Blocker]",
        "0RestedDon" => "Don't add a DON!!",
        "1RestedDon" => "Add 1 DON!! and rest it",
        "2RestedDon" => "Add 2 DON!! and rest them",
        "3RestedDon" => "Add 3 DON!! and rest them",
        "NoMill" => "Don't trash from the top of the deck",
        "PeronaLeaderRest" => "Rest a Character with a cost of 4 or less",
        "PeronaLeaderCost" => "Give a Character -1 cost",
        "Rest2" => "Rest a Character with a cost of 2 or less",
        "Rest5" => "Rest a Character with a cost of 5 or less",
        "Rest6" => "Rest a Character with a cost of 6 or less",
        "KO6" => "K.O. a Character with a cost of 6 or less",
        "Bounce4" => "Return a Character with a cost of 4 or less to the owner's hand",
        "KORested2" => "K.O. a rested Character with a cost of 2 or less",
        "KORested5" => "K.O. a rested Character with a cost of 5 or less",
        "KORested6" => "K.O. a rested Character with a cost of 6 or less",
        "KOCard" => "K.O. a Character",
        "RestCard" => "Rest a Character",
        "SendToHand" => "Return to the owner's hand",
        "CardToBottom" => "Place at the bottom of the deck",
        "CardToTop" => "Place at the top of the deck",
        "Trash2" => "Trash 2 cards from your hand",
        "Trash1Life" => "Trash 1 card from the top of your Life cards",
        "Trash0Life" => "Don't trash a Life card",
        "0ActiveDon" => "Don't add a DON!!",
        "1ActiveDon" => "Add 1 DON!! and set it active",
        "2ActiveDon" => "Add 2 DON!! and set them active",
        "MaxDon" => "Add 4 DON!! and rest them",
        "BottomThisFirst" => "Place this card at the bottom of the deck first",
        "BottomHandFirst" => "Place the hand card at the bottom of the deck first",
        "Gain0Life" => "Don't add a card to your Life",
        "Deploy" => "Play it",
        "AddToTopLife" => "Add it to the top of your Life cards face up",
        "AnyMinus4" => "Give a Character -4000 power",
        "AnyPlus3" => "Give a Character +3000 power",
        "Allow2k" => "Don't return a DON!!",
        "Return1Active" => "Return 1 active DON!! to your DON!! deck",
        "DonTap1" => "Rest 1 of your DON!!",
        "Trash1" => "Trash 1 card from your hand",
        "Trash3" => "Trash 3 cards from your hand",
        "DontTrash" => "Don't trash cards",
        "Draw2" => "Draw 2 cards",
        "DressBlocker" => "Give a {Dressrosa} type Character [Blocker]",
        "DressrosaChar" => "Draw 2 cards, trash 1, then play a {Dressrosa} type Character",
        "ReturnStage" => "Return a Stage to the owner's hand",
        "GainRush" => "Gain [Rush]",
        "GainUnblockable" => "Gain [Unblockable]",
        "KO2Cost" => "K.O. a Character with a cost of 2 or less",
        "KOCost5" => "K.O. a Character with a cost of 5 or less",
        "KORested6Cost" => "K.O. a rested Character with a cost of 6 or less",
        "Minus2Cost" => "Give a Character -2 cost",
        "Minus4Cost" => "Give a Character -4 cost",
        "MinusDon" => "Return 1 DON!! to your DON!! deck",
        "PlayFromTrash" => "Play a Character from your trash",
        "Rest1Don" => "Rest 1 of your opponent's DON!!",
        "KOCost8" => "K.O. a Character with a cost of 8 or less",
        "CantRest3Cost7" => "Up to 3 Characters with a cost of 7 or less can't be rested",
        _ => return None,
    })
}

/// A name run together in camel case, as words: "PeekOppLife" is "Peek opp life".
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod listed {
    use optcg_cards::{CardSets, repo_path};

    use super::*;

    /// A step that uses one of the pieces of wave 2 that choose cards or DON!!.
    fn wave2_step(s: &optcg_cards::v3::Step) -> bool {
        let e = &s.effect;
        e.activate
            || e.don_minus > 0
            || e.freeze
            || e.gain_rush
            || s.targets.iter().any(|t| t.stage_card || t.don_area_card || t.attached_don)
    }

    /// An ability that uses one of the eleven pieces of wave 2.
    fn uses_wave2_piece(a: &optcg_cards::v3::Action) -> bool {
        a.proc.end_of_turn
            || a.proc.my_don_is_returned
            || a.steps.iter().any(|s| wave2_step(s) || s.effect.gain_active_don > 0 || s.effect.heal > 0)
    }

    /// No card the engine plays (every piece it needs, and Standard) puts a key of the sim's data on
    /// a button, and none asks a question that only says "choose". Steps left out on purpose, each
    /// with its reason: none.
    #[test]
    fn every_listed_card_has_words_for_its_buttons_and_questions() {
        let db = CardSets::find(&repo_path("")).current().expect("the current set");
        let (mut buttons, mut questions, mut seen, mut wave2) = (Vec::new(), Vec::new(), 0, 0);
        for i in 0..db.len() {
            let def = db.def(optcg_cards::CardIdx(u16::try_from(i).expect("few cards")));
            if !def.unsupported.is_empty() || optcg_cards::banned(def, optcg_cards::DeckFormat::Standard, &db) {
                continue;
            }
            seen += 1;
            wave2 += usize::from(def.actions.iter().any(uses_wave2_piece));
            for (ai, a) in def.actions.iter().enumerate() {
                for (si, step) in a.steps.iter().enumerate() {
                    for c in &step.effect.choices {
                        let key = c.button_text.as_str();
                        let known = key.strip_prefix("Choice.").map(choice_words).or_else(|| key.strip_prefix("ButtonChoiceType.").map(type_words));
                        if known.flatten().is_none() {
                            buttons.push(format!("{} {}: {key}", def.id, def.name));
                        }
                    }
                    let Some(t) = asked(step).filter(|_| step.effect.don_minus == 0) else { continue };
                    let shown = shown_step(a, si, step, t);
                    let before = laid_out_by(&a.steps, si);
                    let text = def.text.as_ref().map_or("", |t| t.effect.as_str());
                    if asked_words(&db, &shown, text, before).is_none() {
                        questions.push(format!("{} {} a{ai} s{si}: {t:?}", def.id, def.name));
                    }
                }
            }
        }
        assert!(seen > 500 && wave2 > 50, "{seen} cards, {wave2} of wave 2: is this the current set?");
        assert!(buttons.is_empty(), "keys on buttons: {buttons:#?}");
        assert!(questions.is_empty(), "questions without words: {questions:#?}");
    }

    /// Writes every question of the cards the engine plays to the file named by `QUESTIONS_OUT`, one
    /// per line, to compare two versions of the words.
    #[test]
    #[ignore]
    fn dump_every_question() {
        let Ok(out) = std::env::var("QUESTIONS_OUT") else { return };
        let db = CardSets::find(&repo_path("")).current().expect("the current set");
        let mut lines = Vec::new();
        for i in 0..db.len() {
            let def = db.def(optcg_cards::CardIdx(u16::try_from(i).expect("few cards")));
            if !def.unsupported.is_empty() || optcg_cards::banned(def, optcg_cards::DeckFormat::Standard, &db) {
                continue;
            }
            for (ai, a) in def.actions.iter().enumerate() {
                for (si, step) in a.steps.iter().enumerate() {
                    let Some(t) = asked(step).filter(|_| step.effect.don_minus == 0) else { continue };
                    let shown = shown_step(a, si, step, t);
                    let before = si.checked_sub(1).and_then(|k| a.steps.get(k));
                    let text = def.text.as_ref().map_or("", |t| t.effect.as_str());
                    lines.push(format!("{} a{ai} s{si}: {:?}", def.id, asked_words(&db, &shown, text, before)));
                }
            }
        }
        std::fs::write(out, lines.join("\n")).expect("written");
    }

    /// The question of step `si` of action `ai` of card `id`, as the board asks it.
    fn question_of(id: &str, ai: usize, si: usize) -> Option<String> {
        let db = CardSets::find(&repo_path("")).current().expect("the current set");
        let def = db.def(db.idx(id).expect("a card of the set"));
        let a = &def.actions[ai];
        let step = &a.steps[si];
        let t = asked(step)?;
        let shown = shown_step(a, si, step, t);
        let before = si.checked_sub(1).and_then(|k| a.steps.get(k));
        let text = def.text.as_ref().map_or("", |t| t.effect.as_str());
        asked_words(&db, &shown, text, before)
    }

    /// ST13-001 puts a Character of yours on your own Life cards: the words say "your", not "its owner's" (that is
    /// for a card of either side).
    #[test]
    fn a_character_added_to_the_life_cards_says_whose_life_cards() {
        assert_eq!(
            question_of("ST13-001", 0, 0).as_deref(),
            Some("add up to 1 of your Characters with a cost of 3 or more and 7000 power or more to the top of your Life cards face up")
        );
    }

    /// Wave 6 round 4: a rested DON!! for "the same card as in the step before" reads plainly whatever the
    /// filter (Brook's and Yamato's already did): the card, or the Leader, the name or the type it was.
    #[test]
    fn a_rested_don_for_the_card_of_the_step_before_names_the_card_it_was() {
        let plain = |noun: &str| format!("give a rested DON!! to the {noun} you chose in the step before");
        for (id, ai, si, noun) in [
            ("OP12-026", 0, 3, "[Roronoa Zoro]"),
            ("OP12-026", 0, 4, "[Roronoa Zoro]"),
            ("OP12-031", 0, 2, "[Roronoa Zoro]"),
            ("OP12-031", 0, 3, "[Roronoa Zoro]"),
            ("OP13-006", 0, 1, "[Monkey.D.Luffy]"),
            ("OP13-042", 1, 3, "Leader"),
            ("OP14-040", 0, 2, "{Fish-Man} or {Merfolk} type Leader or Character"),
            ("OP16-035", 0, 3, "Leader"),
            ("OP16-035", 0, 4, "Leader"),
        ] {
            assert_eq!(question_of(id, ai, si), Some(plain(noun)), "{id} a{ai} s{si}");
        }
        assert_eq!(
            question_of("OP18-046", 0, 2).as_deref(),
            Some("give a rested DON!! to each of the cards you chose in the step before")
        );
    }

    /// `step` of `a` as the board asks it: nothing chosen yet.
    fn shown_step(a: &optcg_cards::v3::Action, si: usize, step: &optcg_cards::v3::Step, t: &Target) -> EffectStep {
        EffectStep {
            effect: step.effect.clone(),
            target: t.clone(),
            target_overrides: step.target_overrides.clone(),
            exact: false,
            make_room: false,
            number: si + 1,
            steps: a.steps.len(),
            picked: 0,
            left: usize::from(t.target_count),
            chosen_dons: Vec::new(),
            chosen_cards: Vec::new(),
            next_turn: false,
        }
    }

    /// The line of every step of `id`'s abilities that asks for cards, as the board would write it.
    fn lines(db: &CardDb, id: &str) -> Vec<String> {
        let def = db.def(db.idx(id).unwrap_or_else(|| panic!("no card {id}")));
        let text = def.text.as_ref().map_or("", |t| t.effect.as_str());
        let mut out = Vec::new();
        for a in &def.actions {
            for (i, step) in a.steps.iter().enumerate() {
                let Some(t) = asked(step) else { continue };
                let shown = EffectStep {
                    effect: step.effect.clone(),
                    target: t.clone(),
                    target_overrides: step.target_overrides.clone(),
                    exact: false,
                    make_room: false,
                    number: i + 1,
                    steps: a.steps.len(),
                    picked: 0,
                    left: usize::from(t.target_count),
                    chosen_dons: Vec::new(),
                    chosen_cards: Vec::new(),
                    next_turn: false,
                };
                let before = i.checked_sub(1).and_then(|k| a.steps.get(k));
                out.push(question(db, &shown, "X's effect", text, before).text);
            }
        }
        out
    }

    /// The first target of a step that asks the player for cards or DON!!.
    fn asked(step: &optcg_cards::v3::Step) -> Option<&Target> {
        step.targets
            .first()
            .filter(|t| t.target_count > 0 && !t.auto_self && !t.auto_all_matching_targets && !t.auto_copy_previous_targets)
    }

    fn db() -> std::sync::Arc<CardDb> {
        CardSets::find(&repo_path("")).current().expect("the current set")
    }

    /// A hold says which cards: OP15-077 asks for rested Characters of 6000 power or less.
    #[test]
    fn a_hold_says_which_cards_it_may_take() {
        let db = db();
        let said = lines(&db, "OP15-077");
        assert!(
            said.iter().any(|l| l.contains("rested Characters with 6000 power or less")),
            "{said:?}"
        );
        let said = lines(&db, "OP17-020");
        assert!(said.iter().any(|l| l.contains("rested Characters")), "{said:?}");
    }

    /// Cards laid out from the trash are asked for with the kind and the cost the step before gave.
    #[test]
    fn a_pick_from_the_laid_out_trash_says_what_may_be_taken() {
        let db = db();
        let said = lines(&db, "EB05-047");
        assert!(
            said.iter().any(|l| l.contains("play up to 1 Character card with a cost of 2 or less from your trash")),
            "{said:?}"
        );
        let said = lines(&db, "OP13-069");
        assert!(
            said.iter().any(|l| l.contains("Stage card with a cost of 3 or less to your hand from your trash")),
            "{said:?}"
        );
    }

    /// A cost that is at most and at least the same number is that number.
    #[test]
    fn the_same_cost_twice_is_one_cost() {
        let said = lines(&db(), "ST12-013");
        assert!(said.iter().any(|l| l.contains("with a cost of 2")), "{said:?}");
        assert!(said.iter().all(|l| !l.contains("or less and a cost of")), "{said:?}");
    }

    /// The types are written as the cards write them.
    #[test]
    fn types_are_written_as_the_cards_write_them() {
        let said = lines(&db(), "OP11-021");
        assert!(said.iter().any(|l| l.contains("{Fish-Man}")), "{said:?}");
        assert!(said.iter().all(|l| !l.contains("{Fish Man}")), "{said:?}");
    }

    /// Every type name the board can write is spelled as some card text spells it, or is on the
    /// list of the names that stand in no text.
    #[test]
    fn no_type_name_differs_from_the_texts() {
        let db = db();
        let (mut braces, mut types) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        for file in ["data/card_text.jsonl", "data/card_text_1.46b.jsonl"] {
            for line in std::fs::read_to_string(repo_path(file)).expect("a text file").lines() {
                let j: serde_json::Value = serde_json::from_str(line).expect("a line");
                for t in j["types"].as_array().into_iter().flatten().filter_map(|t| t.as_str()) {
                    types.insert(t.to_owned());
                }
                for key in ["effect", "trigger"] {
                    let text = j[key].as_str().unwrap_or_default();
                    for part in text.split('{').skip(1) {
                        if let Some((name, _)) = part.split_once('}') {
                            braces.insert(name.to_owned());
                        }
                    }
                }
            }
        }
        let plain = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
        let (mut differ, mut nowhere) = (Vec::new(), Vec::new());
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..db.len() {
            for &c in &db.def(optcg_cards::CardIdx(u16::try_from(i).expect("few cards"))).categories {
                if !seen.insert(c) {
                    continue;
                }
                let Some(name) = type_name(&db, c, "") else { continue };
                if braces.contains(&name) || types.contains(&name) {
                    continue;
                }
                match braces.iter().chain(&types).find(|t| plain(t) == plain(&name)) {
                    Some(printed) => differ.push(format!("{c}: {name} is {printed} on the cards")),
                    None => nowhere.push(name),
                }
            }
        }
        assert!(differ.is_empty(), "{differ:#?}");
        nowhere.sort();
        assert_eq!(
            nowhere,
            [
                "Eldoraggo Pirates", "Franky Family", "Germa Kingdom", "Gods Priests", "Hot Spring Island",
                "Kouzuki Family", "Kurozumi Family", "New Giant Warrior Pirates", "Nine Red Scabbards",
                "Pirate Fest", "Pirate King", "Prodence Kingdom", "Straw Hat Chase",
                "Tontatta", "Usopps Pirate Crew",
            ],
            "the names no text writes: nothing to check them against"
        );
    }

    /// Every filter of the first target of a step that asks for cards is in the words of its
    /// question, for every card the engine plays (every piece, and Standard). A pick from cards laid
    /// out from the trash must also say what the step that laid them out asked for (OP10-090 Franky:
    /// {Dressrosa}, Character, a cost of 3 or less). Left out on purpose:
    /// the steps listed below, each with the reason.
    #[test]
    fn every_filter_of_a_question_is_in_its_words() {
        let db = db();
        let mut missing = Vec::new();
        let mut cards = 0;
        for i in 0..db.len() {
            let def = db.def(optcg_cards::CardIdx(u16::try_from(i).expect("few cards")));
            if !def.unsupported.is_empty() || optcg_cards::banned(def, optcg_cards::DeckFormat::Standard, &db) {
                continue;
            }
            cards += 1;
            for (ai, a) in def.actions.iter().enumerate() {
                for (si, step) in a.steps.iter().enumerate() {
                    let Some(t) = asked(step).filter(|_| step.effect.don_minus == 0) else { continue };
                    let said = lines_of_step(&db, def, a, si, step, t);
                    let mut wants: Vec<String> = Vec::new();
                    let laid_out = si
                        .checked_sub(1)
                        .map(|k| &a.steps[k])
                        .filter(|b| b.effect.start_top_deck_from_trash && t.top_deck_card)
                        .and_then(|b| b.targets.first());
                    for from in [Some(t), laid_out].into_iter().flatten() {
                        for &kind in &from.only_types {
                            wants.push(["Leader", "Character", "Event", "Stage"][usize::from(kind)].to_owned());
                        }
                        for &c in &from.only_colors {
                            wants.push(["red", "green", "blue", "purple", "black", "yellow"][usize::from(c)].to_owned());
                        }
                        let text = def.text.as_ref().map_or("", |t| t.effect.as_str());
                        for &c in &from.only_categories {
                            wants.extend(type_name(&db, c, text).map(|name| format!("{{{name}}}")));
                        }
                    }
                    if let Some(from) = laid_out {
                        for (n, word) in [(from.cost_or_less, "cost of"), (from.cost_or_more, "cost of"), (from.original_cost_or_less, "base cost of"), (from.original_cost_or_more, "base cost of")] {
                            if n > 0 {
                                wants.push(format!("{word} {n}"));
                            }
                        }
                        if from.power_x_or_less > 0 && from.power_x_or_less == from.power_x_or_more {
                            wants.push(format!("{} power", from.power_x_or_less));
                        } else if from.power_x_or_less > 0 {
                            wants.push(format!("{} power or less", from.power_x_or_less));
                        }
                        wants.extend(from.only_names.iter().chain(&from.not_names).map(|n| format!("[{n}]")));
                    }
                    for (n, word) in [(t.cost_or_less, "cost of"), (t.cost_or_more, "cost of"), (t.original_cost_or_less, "base cost of"), (t.original_cost_or_more, "base cost of"), (t.combined_cost_x_or_less, "total cost of")] {
                        if n > 0 {
                            wants.push(format!("{word} {n}"));
                        }
                    }
                    if t.power_x_or_less > 0 && t.power_x_or_less == t.power_x_or_more {
                        wants.push(format!("{} power", t.power_x_or_less));
                    } else {
                        if t.power_x_or_less > 0 {
                            wants.push(format!("{} power or less", t.power_x_or_less));
                        }
                        if t.power_x_or_more > 0 {
                            wants.push(format!("{} power or more", t.power_x_or_more));
                        }
                    }
                    if t.original_power_x_or_less > 0 && t.original_power_x_or_less == t.original_power_x_or_more {
                        wants.push(format!("{} base power", t.original_power_x_or_less));
                    } else {
                        if t.original_power_x_or_less > 0 {
                            wants.push(format!("{} base power or less", t.original_power_x_or_less));
                        }
                        if t.original_power_x_or_more > 0 {
                            wants.push(format!("{} base power or more", t.original_power_x_or_more));
                        }
                    }
                    if t.has_trigger {
                        wants.push("a [Trigger]".to_owned());
                    }
                    if t.cost_don_or_less {
                        wants.push("cost equal to or less than the number of DON!! cards".to_owned());
                    }
                    if t.has_blocker {
                        wants.push("[Blocker]".to_owned());
                    }
                    if t.power_zero {
                        wants.push("0 power or less".to_owned());
                    }
                    if t.by_text_power_is_zero {
                        wants.push("0 power".to_owned());
                    }
                    for &a in &t.only_strike_types {
                        wants.push(format!("<{}>", ATTRIBUTES.get(usize::from(a)).copied().unwrap_or("None")));
                    }
                    if t.not_self {
                        wants.push("other than this card".to_owned());
                    }
                    for n in &t.name_overrides {
                        wants.push(format!("or [{n}]").replace("or [", "["));
                    }
                    if t.require_previous_targets {
                        wants.push("in the step before".to_owned());
                    }
                    if t.rested_only {
                        wants.push("rested".to_owned());
                    }
                    if t.active_only {
                        wants.push("active".to_owned());
                    }
                    for n in &t.only_names {
                        wants.push(format!("[{n}]"));
                    }
                    for n in &t.not_names {
                        wants.push(format!("other than [{n}]").replace("other than [", "["));
                    }
                    if t.no_duplicate_names {
                        wants.push("different card names".to_owned());
                    }
                    for w in wants {
                        if !said.contains(&w) {
                            missing.push(format!("{} {} a{ai} s{si}: {w:?} not in {said:?}", def.id, def.name));
                        }
                    }
                }
            }
        }
        assert!(cards > 500, "{cards} cards: is this the current set?");
        assert!(missing.is_empty(), "{} filters left out: {missing:#?}", missing.len());
    }

    /// The line of step `si` of `a`, as `lines` writes it.
    fn lines_of_step(db: &CardDb, def: &optcg_cards::CardDef, a: &optcg_cards::v3::Action, si: usize, step: &optcg_cards::v3::Step, t: &Target) -> String {
        let text = def.text.as_ref().map_or("", |t| t.effect.as_str());
        let shown = EffectStep {
            effect: step.effect.clone(),
            target: t.clone(),
            target_overrides: step.target_overrides.clone(),
            exact: false,
            make_room: false,
            number: si + 1,
            steps: a.steps.len(),
            picked: 0,
            left: usize::from(t.target_count),
            chosen_dons: Vec::new(),
            chosen_cards: Vec::new(),
            next_turn: false,
        };
        let before = si.checked_sub(1).and_then(|k| a.steps.get(k));
        question(db, &shown, "X's effect", text, before).text
    }

    /// A price that names more DON!! than there are to return asks for the ones there are, and
    /// says how many are left, as every step that takes DON!! does (OP02-085 Magellan).
    #[test]
    fn a_price_with_too_few_don_says_how_many_are_asked_and_left() {
        let db = db();
        let def = db.def(db.idx("OP02-085").expect("Magellan"));
        let (a, i, step) = def
            .actions
            .iter()
            .find_map(|a| a.steps.iter().position(|s| s.effect.don_minus >= 2).map(|i| (a, i, &a.steps[i])))
            .expect("a price of 2 or more");
        let t = step.targets.first().expect("a target").clone();
        let mut shown = shown_step(a, i, step, &t);
        shown.left = 1;
        let text = question(&db, &shown, "Magellan's effect", "", None).text;
        assert_eq!(
            text,
            "Magellan's effect: choose 1 DON!! to return to your DON!! deck. 1\u{a0}left."
        );
        shown.left = usize::from(step.effect.don_minus);
        let text = question(&db, &shown, "Magellan's effect", "", None).text;
        assert!(text.contains(&format!("choose {} DON!!", step.effect.don_minus)), "{text}");
    }
}
