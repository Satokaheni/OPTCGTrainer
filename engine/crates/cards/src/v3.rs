//! Typed V3 card actions.
//!
//! A setting gets a typed field here in the same task that implements its
//! behaviour in `optcg_core`. [`convert`] reports every non-default setting
//! that no typed field consumed; a card with any of those is refused.

use std::collections::BTreeSet;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::settings::settings_of;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub desc: String,
    /// The sim's `temp`: the action ignores its card's negation and [Once Per Turn] (sim
    /// `CanUseV3Action` 2637, 2645; `V3PassiveInEffect` 3113; `CanUseV3ActionStep` 3616).
    pub temp: bool,
    pub proc: Proc,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub details: Details,
    pub targets: Vec<Target>,
    /// Other descriptions of the card a target slot may take, each read as a whole target with the
    /// slot's own flags left aside: a card passes one of them or the slot's target (sim
    /// `CheckCardIsViableTargetV3` 4230-4241). How many are taken, which cards are listed and which
    /// are filled by themselves still follow the slot's target (sim 4631, 31996). Only the five fields
    /// [`Target::from_override`] reads are typed; a card whose override has any other is refused.
    pub target_overrides: Vec<Target>,
    pub effect: Effect,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proc {
    /// A continuous effect, in force while its card is on the field.
    pub passive: bool,
    /// The effect is a card's [Trigger] (CR 10-1-5).
    pub trigger: bool,
    /// [On Play]: queued when the card is played.
    pub on_play: bool,
    /// [Activate: Main] on a card on the field, or [Main] on an Event in hand (CR 8-1-3-2-1).
    pub activate_main: bool,
    /// [When Attacking]: queued when this card's attack target is chosen (CR 7-1-1-3).
    pub on_attack: bool,
    /// [On Your Opponent's Attack]: queued for the player being attacked (CR 7-1-1-3).
    pub on_opponent_attack: bool,
    /// [On K.O.]: queued when this Character is K.O.'d.
    pub on_ko: bool,
    /// [Counter] on an Event, activated from hand in the Counter Step (CR 7-1-3-1-2).
    pub counter: bool,
    /// Queued for a Character whose owner's Leader attacks.
    pub my_leader_attacks: bool,
    /// Queued for a card whose owner's Leader is the attack target.
    pub my_leader_attacked: bool,
    /// [Your Turn] (CR 10-2-11).
    pub your_turn: bool,
    /// [Opponent's Turn] (CR 10-2-12).
    pub opponent_turn: bool,
    /// [Once Per Turn] (CR 10-2-13).
    pub once_per_turn: bool,
    /// 0: no condition. Otherwise the owner's hand may hold at most this many cards.
    pub hand_x_or_less: u8,
    /// 0: no condition. Otherwise the owner needs at least this many active DON!! in the cost area.
    pub available_don: u8,
    /// 0: no condition. Otherwise this many DON!! must be given to the card itself (sim
    /// `CanUseV3Action` 2776, `V3PassiveInEffect` 3244).
    pub don_x: u8,
    /// Empty: no condition. Otherwise the owner's Leader must have one of these names.
    pub leader_name_required: Vec<String>,
    /// Empty: no condition. Otherwise the owner's Leader must have one of these types.
    pub leader_category_required: Vec<u16>,
    /// 0: no condition. Otherwise some Character of either player must have a current cost of this
    /// or more (sim `CanUseV3Action` 2801, `V3PassiveInEffect` 3519, `CharacterCostXOrMoreExists`
    /// 28425, which counts the card's own Character too).
    pub cost_x_or_more_exists: u8,
    /// 0: no condition. Otherwise the owner's opponent must have a Character (not a Leader) with a
    /// base power of this or more: its printed power (sim `CanUseV3Action` 3003, `V3PassiveInEffect`
    /// 3281, `PlayerHasXCardsWithBasePowerXOrMore` 28477, `GetCardOriginalPower` 28694).
    pub opp_char_base_x_or_more: i32,
    /// Only while the card is on the turn it was played, from when it was played until its owner's
    /// next Refresh Phase. An action's own check (sim `CanUseV3Action` 3089), so a passive never
    /// reads it: `V3PassiveInEffect` has no such line.
    pub first_turn_only: bool,
    /// The card must be active.
    pub active: bool,
    /// The card must be rested.
    pub rested: bool,
    /// [End of Your Turn]: queued when its owner's turn ends (sim `CheckEndOfTurnActions` 24965).
    pub end_of_turn: bool,
    /// Queued each time DON!! of the card's owner goes back to the DON!! deck from a pick (sim
    /// `CheckDonReturnedActions` 15264).
    pub my_don_is_returned: bool,
    /// On a passive: the owner needs Characters of this printed cost or more, at least
    /// `ally_cost_count` of them (at least 1 when that is 0).
    pub ally_base_cost_or_more: u8,
    pub ally_cost_count: u8,
    /// 0: no condition. Otherwise the owner needs a Character, this card's own included, whose
    /// current cost is this or more (sim `CanUseV3Action` 2903, `V3PassiveInEffect` 3702,
    /// `CharacterCostXOrMoreExists` 29587). A Leader or a Stage never counts.
    pub ally_cost_or_more: u8,
    /// 0: no condition. Otherwise the owner's trash needs at least this many cards of any kind
    /// (sim `CanUseV3Action` 2831, `V3PassiveInEffect` 3324).
    pub trash_x_or_more: u8,
    /// 0: no condition. Otherwise the owner needs at least this many Life cards, face up or down
    /// (sim `CanUseV3Action` 2875, `V3PassiveInEffect` 3674).
    pub life_x_or_more: u8,
    /// 0: no condition. Otherwise the owner may have this many Life cards or fewer, face up or down
    /// (sim `CanUseV3Action` 2879, `V3PassiveInEffect` 3678). With no Life it always holds.
    pub life_x_or_less: u8,
    /// 0: no condition. Otherwise the owner's Life cards, counted from the top down to the first
    /// face-up one, must number at least this many (sim `CanUseV3Action` 2944, `NumTopFacedownLife`
    /// 18324). Read when an ability is queued or offered, never again.
    pub facedown_life: u8,
    /// The owner has at least one Character and none has a printed Counter.
    pub field_is_only_counterless: bool,
    /// An effect trashed a card from the owner's hand this turn.
    pub my_hand_trashed: bool,
    /// Queued when the owner's Leader's effect trashes a card from the owner's hand (sim
    /// `CheckForMyHandTrashEffects` 27484, called from the `TrashCard` step 2094). It is read on
    /// the owner's Leader and Characters, and only after a step the owner takes for themselves.
    pub hand_sent_to_trash_my_leader_effect: bool,
    /// [On K.O.] that is queued only when an effect of the other player K.O.'d this card, never in
    /// battle (sim `QueueUpOnKOActions` 27485).
    pub on_ko_effect_only: bool,
    /// Empty: no condition. Otherwise the owner needs another Character or a Stage with one of these
    /// names, never this card itself and never the Leader (sim `CharacterNameIsInDeploy` 13438).
    pub name_in_your_deploy: Vec<String>,
    /// 0: no condition. Otherwise the DON!! given to the owner's Leader and Characters, whichever
    /// card holds them, number at least this many (sim `CountOfAttachedDon` 19375).
    pub self_attached_don: u8,
    /// A replacement effect: only for a removal by the opponent's effect.
    pub only_opp_actions: bool,
    /// Replacement ("instead") effects (CR 8-1-3-4): this card would be trashed, returned to hand,
    /// placed at the bottom of the deck, added to Life, or K.O.'d by an effect.
    pub pre_trash: bool,
    pub pre_bounce: bool,
    pub pre_deck_bottom: bool,
    pub pre_send_to_top_life: bool,
    pub pre_send_to_bottom_life: bool,
    pub pre_ko_effect_only: bool,
    /// The same for any K.O., in battle too (sim `QueueUpPreKOAction` 18997); only the opponent's
    /// effects when `only_opp_actions` is set.
    pub pre_ko: bool,
    /// The same, for any of the owner's Characters (this one included).
    pub pre_ally_trash: bool,
    pub pre_ally_bounce: bool,
    pub pre_ally_deck_bottom: bool,
    pub pre_ally_send_to_top_life: bool,
    pub pre_ally_send_to_bottom_life: bool,
    pub pre_ally_ko_effect_only: bool,
    /// Empty: any Character. Otherwise the ally replacements cover only Characters of these types.
    pub pre_ally_category: Vec<u16>,
    /// 0: no condition. Otherwise the owner needs at least this many rested Characters, the card
    /// itself counting when it is one (sim `CanUseV3Action` 3212, `V3PassiveInEffect` 3642).
    pub self_rested_characters: u8,
    /// 0: no condition. Otherwise some Character of either player has a current cost of 0 or of
    /// this many or more (sim `CanUseV3Action` 2851, `V3PassiveInEffect` 3658).
    pub cost_zero_or_x_or_more_exists: u8,
    /// Some Character of either player, the card's own included, has a current cost of 0 (sim
    /// `CanUseV3Action` 2847, `V3PassiveInEffect` 3654, `AnyCharacterCostXOrLessExists` 29490).
    pub cost_zero_exists: bool,
    /// Ours (`engine/cards/by-text.jsonl`): one of the owner's opponent's Characters has a current
    /// cost of 0, where the card's words say "your opponent has a Character with a cost of 0".
    pub by_text_opp_cost_zero_exists: bool,
    /// Ours (`engine/cards/by-text.jsonl`): 0, no condition. Otherwise the owner's opponent has at least 2 Characters
    /// with a printed cost of this or more, where the card's words say "your opponent has 2 or more Characters with a
    /// base cost of 4 or more" (ST38-013).
    pub by_text_opp_two_base_cost_or_more: u8,
    /// 0: no condition. Otherwise the owner's DON!! on the field, plus this, may not be more than
    /// the opponent's (sim `CanUseV3Action` 2802, `V3PassiveInEffect` 3570).
    pub don_x_less_than_opp: u8,
    /// 0: no condition. Otherwise the owner may have this many DON!! on the field or fewer, none
    /// included (sim `CanUseV3Action` 2798, `V3PassiveInEffect` 3582).
    pub don_x_or_less: u8,
    /// Queued when this Character is rested, by its owner's own cost or effect, or the attack (sim
    /// `QueueUpYouRestedCharacterActions` 17217).
    pub on_rest: bool,
    /// 0: no condition. Otherwise the card's own power now is this or more, a negative one staying
    /// negative (sim `CanUseV3Action` 3150, `V3PassiveInEffect` 3332).
    pub power_x_or_more: i32,
    /// 0: no condition. Otherwise the owner's hand holds this many cards or more (sim
    /// `CanUseV3Action` 2871, `V3PassiveInEffect` 3566).
    pub hand_x_or_more: u8,
    /// A replacement effect for the owner's Characters whose printed power is this or less (sim
    /// `AllyMatchesPreConditions` 18986, `GetCardOriginalPower`). 0: any.
    pub pre_ally_original_power_or_lower: i32,
    /// Ours (`engine/cards/by-text.jsonl`): a [Trigger] that says "Activate this card's [On Play] effect".
    /// It does nothing while the owner's [On Play] effects are negated (the official answer on OP09-081
    /// with OP08-106 Nami).
    pub by_text_activates_on_play: bool,
    /// 0: no condition. Otherwise the owner's Leader has at least this many printed colours (sim
    /// `CanUseV3Action` 3040, `V3PassiveInEffect` 3316, `LeaderColorCount` 27522).
    pub leader_color_count_or_more: u8,
    /// Empty: no condition. Otherwise one of the owner's Leader's attributes is one of these, indexed
    /// as [`Target::only_strike_types`] (sim `CanUseV3Action` 2996, `V3PassiveInEffect` 3296).
    pub leader_strike_type_required: Vec<u8>,
    /// Queued for each Leader, of either player, whose first step's first target accepts a Character
    /// being K.O.'d, read while it is still on the field with its DON!! (sim `QueueUpCharacterKOdEffects`
    /// 28567, `TempCheckCardIsViableTargetV3` 17437): the target is only that filter, and nothing is chosen.
    pub your_character_matching_target_k_od: bool,
    /// The action runs only when `QueueUpEndOfTurnAction` queued it, at the end of that turn, and nothing
    /// reads its conditions or its card's negation then (sim `QueueUpThenAtEndOfTurnActions` 24686; the
    /// setting itself is read nowhere).
    pub queued_end_of_turn: bool,
    /// A replacement effect (CR 8-1-3-4): its owner would take damage, by an attack once its powers are
    /// compared and won, or by an effect (sim `QueueUpPreDamageAction` 28947, `IsReplacementEffect`).
    pub pre_take_damage: bool,
}

/// One step's conditions and flow. Every number is "no condition" at 0 and every list when empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Details {
    /// When the step can't run, or its targets aren't all chosen, the whole effect ends. When false
    /// a step that can't run is skipped.
    pub required: bool,
    /// No Cancel button at this step.
    pub no_cancel: bool,
    /// Ask "use this?" (Cancel / UseV3OnPlay) before the step runs.
    pub confirm_action: bool,
    /// The effect ends after this step, even when more steps follow.
    pub end_after_step: bool,
    /// The target slots that must be filled completely: no Select button while choices remain.
    pub full_targets_required: Vec<u8>,
    /// The step runs only if the previous step chose at least one target.
    pub has_previous_targets: bool,
    pub hand_x_or_less: u8,
    pub hand_x_or_more: u8,
    pub opp_hand_x_or_more: u8,
    /// Empty: no condition. Otherwise the resolving player's Leader must have one of these names
    /// (sim `CanUseV3ActionStep` 3620, which reads the Leader of the player taking the step; and
    /// `V3PassiveInEffect` 3419 for a passive's first step, which reads the owner's).
    pub leader_name_required: Vec<String>,
    /// Empty: no condition. Otherwise the resolving player's Leader must have one of these types
    /// (sim `CanUseV3ActionStep` 3628, and `V3PassiveInEffect` 3403 for a passive's first step).
    pub leader_category_required: Vec<u16>,
    /// Empty: no condition. Otherwise the step runs only while none of these names is on one of the
    /// effect's card's owner's other Characters or Stages (sim `CanUseV3ActionStep` 3780, which
    /// asks `CharacterNameIsInDeploy` 12378 and so ignores the Leader and the effect's own card).
    pub ally_name_not_in_play: Vec<String>,
    /// 0: no condition. Otherwise the resolving player's trash needs at least this many cards when
    /// the step starts, so a cost paid by an earlier step counts (sim `CanUseV3ActionStep` 3922).
    pub trash_x_or_more: u8,
    /// Active DON!! in the resolving player's cost area.
    pub available_don: u8,
    /// 0: no condition. Otherwise the resolving player may have this many Life cards or fewer,
    /// face up or down (sim `CanUseV3ActionStep` 4071).
    pub life_x_or_less: u8,
    /// 0: no condition. Otherwise the resolving player needs this many Life cards or more, face up
    /// or down, when the step starts (sim `CanUseV3ActionStep` 4103).
    pub life_x_or_more: u8,
    /// 0: no condition. Otherwise the resolving player's opponent may have this many Life cards or
    /// fewer when the step starts (sim `CanUseV3ActionStep` 4095).
    pub opp_life_x_or_less: u8,
    /// The step runs unless the resolving player has 5 Characters all of this cost or more.
    pub board_less_than_cost_x: u8,
    /// At least this many cards in the effect's look list (the sim's `lgo_TopDeck`).
    pub top_deck_count_or_more: u8,
    /// A card of one of these types is in the look list.
    pub top_deck_has_category: Vec<u16>,
    /// 0: no condition. Otherwise the resolving player needs this many DON!! on their field (the
    /// cost area, rested or not, and given to cards), read when the step starts and again as each
    /// pick is made (sim `CanUseV3ActionStep` 3983, `DonOnField` 28450).
    pub don_x_or_more: u8,
    /// The step runs only while the resolving player has no more DON!! on their field than the
    /// other player (sim `CanUseV3ActionStep` 3975).
    pub less_or_eq_don: bool,
    /// Empty: no condition. Otherwise the resolving player needs at least `category_in_play_count`
    /// (one when 0) Characters with any of these types, a Character with two of them counted once
    /// (sim `CanUseV3ActionStep` 3843, `NumCategoryCharactersInPlay` 27905).
    pub category_in_play_required: Vec<u16>,
    pub category_in_play_count: u8,
    /// Empty: no condition. Otherwise the resolving player needs at least one Character, and each
    /// has one of these types (sim 3783, `PlayerFieldIsOnlyCategories` 26516).
    pub field_is_only_category: Vec<u16>,
    /// 0: no condition. Otherwise the Leader of the effect card's owner has at least this many
    /// printed colours (sim 3895).
    pub leader_color_count_or_more: u8,
    /// 0: no condition. Otherwise the resolving player has at least this many rested Characters
    /// when the step starts (sim `CanUseV3ActionStep` 3791).
    pub self_rested_characters: u8,
    /// 0: no condition. Otherwise the resolving player's opponent has a Character, never a Leader,
    /// whose power now is this or more when the step starts (sim 4150, 29708).
    pub opp_power_x_or_more: i32,
    /// The step runs only while the resolving player's Leader doesn't stop [On Play] effects (sim
    /// 3965, `CanUseOnPlayAbilities` 34074).
    pub can_use_on_plays: bool,
    /// 0: no condition. Otherwise the resolving player's Life cards, counted from the top down to
    /// the first face-up one, number at least this many when the step starts (sim 4115).
    pub facedown_life: u8,
    /// 0: no condition. Otherwise the resolving player has a Character, the card itself counted,
    /// whose current cost is this or more when the step starts (sim 4131).
    pub ally_cost_or_more: u8,
    /// 0: no condition. Otherwise some Character of either player has a current cost of at least
    /// this (sim 3867, `CharacterCostXOrMoreExists` 29587).
    pub character_cost_x_or_more: u8,
    /// 0: no condition. Otherwise the resolving player has this many active DON!! in the cost area or
    /// fewer when the step starts; DON!! given to cards are neither active nor rested (sim 3999,
    /// `AvailableDon` 9071; CR 4-4-2).
    pub less_than_x_available_don: u8,
}

/// Which cards a step may choose. With `target_count` 0 and no `auto_*` flag nothing is asked and
/// nothing is chosen: the target is then only a filter, read by `start_top_deck_from_trash` (which
/// cards make the look list) and by a passive's field effect (`field_cant_attack`). Any other
/// setting of that step, such as trashing, adding to hand or playing, acts on no card.
///
/// Location flags say which areas the card may be in; with none set nothing is a target. With
/// neither `friendly_only` nor `enemy_only` set, either player's cards qualify. Every number is
/// "no condition" at 0 and every list when empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Target {
    /// How many cards to choose ("up to" unless the step is `required`). The sim writes 999 for "any
    /// number" (ST16-002, OP06-014), which is more than a byte holds.
    pub target_count: u16,
    pub hand_card: bool,
    pub deployed_character: bool,
    pub leader: bool,
    pub trash_card: bool,
    /// A card in the effect's look list.
    pub top_deck_card: bool,
    pub friendly_only: bool,
    pub enemy_only: bool,
    /// The effect's own card is the target, with no choice.
    pub auto_self: bool,
    /// Every card that qualifies is a target, with no choice.
    pub auto_all_matching_targets: bool,
    /// The cards the previous step chose are this slot's targets, whatever this target's other
    /// settings say (sim `RemainingTargetsToSelect` 30690). Nothing is asked.
    pub auto_copy_previous_targets: bool,
    /// Current cost.
    pub cost_or_less: u8,
    pub cost_or_more: u8,
    /// Current cost 0 or less.
    pub cost_zero: bool,
    /// Printed cost.
    pub original_cost_or_less: u8,
    /// 0: no condition. Otherwise the printed cost is this or more (sim 4494 neighbours: `OriginalCostOrMore`).
    pub original_cost_or_more: u8,
    /// Ours (`engine/cards/by-text.jsonl`): `OnlyCategories` asks of a Leader only, never of a Character.
    /// P-136 Usopp gives a DON!! to "your {Straw Hat Crew} type Leader or 1 of your Characters".
    pub by_text_categories_leader_only: bool,
    /// The chosen cards' costs add up to at most this, counting the previous step's targets too
    /// when `second_cost_or_less_check_prev_target` is set.
    pub combined_cost_x_or_less: u8,
    pub only_categories: Vec<u16>,
    /// Indexed like [`crate::Color`].
    pub only_colors: Vec<u8>,
    pub only_names: Vec<String>,
    pub not_names: Vec<String>,
    /// Indexed like [`crate::CardKind`]: 0 Leader, 1 Character, 2 Event, 3 Stage.
    pub only_types: Vec<u8>,
    /// No name already chosen in this step or by the previous steps.
    pub no_duplicate_names: bool,
    pub second_cost_or_less_check_prev_target: bool,
    /// 0: no condition. Otherwise the card's power now is this or less, DON!! counted only in its
    /// owner's turn (sim `CheckCardIsViableTargetV3` 4409).
    pub power_x_or_less: i32,
    /// The card isn't rested (sim 4546).
    pub active_only: bool,
    /// The card is rested (sim 4550).
    pub rested_only: bool,
    /// A Stage card (sim `RemainingValidV3Targets` 4730).
    pub stage_card: bool,
    /// A DON!! card in the cost area (sim 4758): one pick names a kind of DON!!, not a card.
    pub don_area_card: bool,
    /// A DON!! card given to a Leader or Character (sim 4640).
    pub attached_don: bool,
    /// 0: no condition. Otherwise the card's printed power, with any base power change but no DON!!
    /// or other effect, is this or less (sim `CheckCardIsViableTargetV3` 4462, `GetCardOriginalPower`
    /// 29868).
    pub original_power_x_or_less: i32,
    /// 0: no condition. Otherwise the card's power now is this or more (sim 4498).
    pub power_x_or_more: i32,
    /// The card has a [Trigger] and its effects aren't negated (sim 4581, `CardHasATrigger` 16793).
    pub has_trigger: bool,
    /// Not the effect's own card (sim 4256).
    pub not_self: bool,
    /// Empty: no condition. A card with one of these names passes everything after the checks of
    /// side, cost and chosen cards, whatever else the target asks (sim 4370, `CardHasNames` 32940).
    pub name_overrides: Vec<String>,
    /// Only a card the previous step chose in its first target (sim 4286). Not read for
    /// `auto_self` (sim 31959).
    pub require_previous_targets: bool,
    /// The card's current cost may be at most the DON!! its chooser has on the field: the cost
    /// area, rested or active, and given to cards (sim 4366, `DonOnField`).
    pub cost_don_or_less: bool,
    /// 0: no condition. Otherwise the card's printed power with the changes of its base power, no
    /// DON!! and no gifts, is this or more, in any area (sim 4494, `GetCardOriginalPower` 29868).
    pub original_power_x_or_more: i32,
    /// Only the guide text of the sim's prompt counts it (sim 32058): nothing reads it.
    pub override_ui_target_count: u16,
    /// Empty: no condition. Otherwise one of the card's attributes is one of these (sim 4405,
    /// `CardMatchesStrikeTypes` 14283): 0 Strike, 1 Slash, 2 Ranged, 3 Special, 4 Wisdom.
    pub only_strike_types: Vec<u8>,
    /// The card's power now is 0 or less (sim 4413).
    pub power_zero: bool,
    /// Ours (`engine/cards/by-text.jsonl`): the card's power now is exactly 0 (OP06-103 Kawamatsu,
    /// "with 0 power"; the official answer: a Character below 0 can't be chosen).
    pub by_text_power_is_zero: bool,
    /// The card has [Blocker], one it was given and `LoseBlocker` counted (sim 4585).
    pub has_blocker: bool,
    /// The card has no [Blocker], read as `has_blocker` reads it (sim 4589).
    pub not_blocker: bool,
}

/// One button of a choice step: pressing it continues the effect at `jump_to_step`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub button_text: String,
    pub jump_to_step: u8,
    /// Ours, from `engine/cards/by-text.jsonl`: the card's words don't offer this button, so it
    /// isn't offered. The buttons after it keep their numbers.
    pub by_text_not_offered: bool,
}

/// What a step does. The sim runs these in a fixed order, not the card's text order. Every number
/// is "nothing" at 0 and every flag when false.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effect {
    /// The keyword effect [Blocker] (CR 10-1-4), when on a passive action.
    pub blocker: bool,
    /// The battle ends with no damage (sim 798, `ResolveActionAndEndCombat` 14597). The only card with it
    /// (EB05-052) is a damage replacement, and the engine ends the battle whose damage it replaced where
    /// that damage waits, not here.
    pub end_combat: bool,
    /// Passive: [Rush: Character], attack Characters the turn it is played (CR 10-1-1-2).
    pub rush_characters: bool,
    /// Passive: added to the card's cost while it is a Character.
    pub passive_cost_change: i8,
    /// Passive: added to the card's power.
    pub passive_power_change: i32,
    /// Passive: the card can't attack.
    pub passive_cant_attack: bool,
    /// Passive: added to the card's cost while it is in its owner's hand.
    pub hand_cost_change: i8,
    /// Passive: the card's Counter while in hand.
    pub hand_counter_change: i32,
    /// Passive: while this Character is rested, its owner's opponent may attack only Characters of
    /// its name.
    pub opponent_can_only_attack_my_name: bool,
    /// The look list becomes this many cards from the top of the resolving player's deck.
    pub start_top_deck: u8,
    /// The look list's cards are revealed to both players as they are looked at.
    pub reveal_top_deck_to_opponent: bool,
    /// The look list becomes the resolving player's trash cards that match the step's first target.
    pub start_top_deck_from_trash: bool,
    /// Rest this many of the resolving player's active DON!! (a cost).
    pub don_tap: u8,
    /// The resolving player draws this many.
    pub draw_cards: u8,
    /// Up to this many cards from the top of the effect's player's deck go to their trash, the top
    /// one first (sim 875).
    pub mill_deck: u8,
    /// The effect's player takes up to this many DON!! from the DON!! deck, rested (sim 1063).
    pub gain_rested_don: u8,
    /// The effect's player takes up to this many DON!! from the DON!! deck, active (sim 1050).
    pub gain_active_don: u8,
    /// This many cards from the top of the resolving player's deck go to the top of their Life
    /// face down (sim 944).
    pub heal: u8,
    /// Set every chosen Leader, Character, Stage and DON!! active (sim 1614).
    pub activate: bool,
    /// The chosen cards stay as they are in their owner's next Refresh Phase (sim 2144).
    pub freeze: bool,
    /// The chosen Characters may attack as if they had not just been played (sim 2047).
    pub gain_rush: bool,
    /// Return this many DON!! of the resolving player's field to the DON!! deck, one pick at a
    /// time, as the price of the effect (sim 3903, 17410).
    pub don_minus: u8,
    /// The resolving player can't play Character cards for the rest of the turn.
    pub cant_play_any_characters_to_field: bool,
    /// Trash the effect's own card from the field or hand.
    pub trash_self: bool,
    /// Rest the effect's own card (a cost).
    pub rest_self: bool,
    /// Play the effect's own card as a Character or Stage, from its owner's hand or trash, or from
    /// no area when it is a [Trigger] (sim 1324).
    pub deploy_self: bool,
    /// Play the chosen card (from hand or the look list) as a Character or Stage.
    pub deploy_character: bool,
    /// Rest the chosen Leaders and Characters (sim 1542).
    pub rest: bool,
    /// Each chosen card takes one rested DON!! from its owner's cost area (sim 1493).
    pub attach_rested_don: bool,
    /// The chosen cards can't attack until the end of their owner's next turn's End Phase.
    pub cant_attack: bool,
    /// Power added to the chosen cards for the rest of the turn.
    pub buff_power: i32,
    /// Power added to the chosen cards for the rest of the battle.
    pub buff_combat_power: i32,
    /// Power added to the chosen cards for the rest of the battle, this much for each card and DON!! the
    /// step before chose in its first target, whatever became of them; nothing when it chose none (sim
    /// 1832, `lPrevTargets` 17104).
    pub buff_combat_x_per_prev_targets: i32,
    /// The chosen cards gain [Unblockable] for the rest of the turn.
    pub gain_unblockable: bool,
    /// Ours (`engine/cards/by-text.jsonl`): the [Unblockable] lasts for this battle only, as "your
    /// opponent cannot activate [Blocker] during this battle" says (OP06-055 Garp).
    pub by_text_this_battle: bool,
    /// The chosen cards' effects are negated for the rest of the turn.
    pub silence: bool,
    /// Trash the chosen cards: from hand, the field or the Stage area.
    pub trash_card: bool,
    /// Add the chosen cards to their owner's hand.
    pub send_to_hand: bool,
    /// Place the chosen cards at the bottom of their owner's deck.
    pub send_to_deck_bottom: bool,
    /// The steps after this one resolve for the other player (the sim's `bOpponentReaction`).
    pub force_opponent: bool,
    /// The look list goes to the bottom of the deck, in an order the player picks.
    pub top_deck_to_deck_bottom: bool,
    /// The look list goes back on top of the deck, in an order the player picks.
    pub top_deck_to_deck_top: bool,
    /// On a passive action: Characters matching the step's first target can't attack.
    pub field_cant_attack: bool,
    /// The chosen cards' base power becomes this, until the next turn begins (sim
    /// `DoV3ActionStep` 1780: the change from the printed power is stored, and the larger change
    /// wins; it is cleared with the other once-per-turn marks, `RefreshCardOncePerTurns` 7230).
    pub set_base_power: i32,
    /// Added to each chosen Character's cost until the end of the turn (sim 1600 `ChangeCardCost`
    /// adds to `iCostChange`, cleared at the end of every turn, 23498, 23622).
    pub change_cost: i8,
    /// The chosen cards' effects are negated until the end of their owner's turn (sim 2072;
    /// `CheckEndOfTurnActions` 23636 clears it when its owner's turn ends).
    pub silence_to_owners_end: bool,
    /// The chosen cards gain [Banish] until the next turn begins (sim 1820, cleared at 7257).
    pub gain_banish: bool,
    /// The chosen cards gain [Double Attack] until the next turn begins (sim 2013, cleared at 7258).
    pub gain_double_attack: bool,
    /// The chosen cards gain [Blocker] until the end of the next turn of their owner's opponent
    /// (sim 1838; `CheckOpponentEndOfTurnActions` 23525 clears it at the end of any turn that isn't
    /// its owner's).
    pub gain_blocker_to_opp_end: bool,
    /// Passive on a Leader: its owner's [On Play] effects don't activate (sim
    /// `CanUseOnPlayAbilities` 32784).
    pub no_on_plays: bool,
    /// The resolving player's opponent's [On Play] effects don't activate until the end of that
    /// opponent's turn (sim 746 puts the mark on their Leader; 23669 clears it at the end of its
    /// owner's turn).
    pub opp_no_on_play_to_turn_end: bool,
    /// Passive: +1000 power for every this many cards in its owner's trash (sim
    /// `CardV3PassivePowerChanges` 12493).
    pub passive_1k_per_x_trash: u8,
    /// Passive: the card can't be K.O.'d by effects (sim `CardHasV3PassiveNoncombatImmunity`
    /// 12588), whoever's they are.
    pub immune_to_noncombat: bool,
    /// Ours (`engine/cards/by-text.jsonl`): the card can't be K.O.'d by an effect of its owner's
    /// opponent, though its owner's own effect may (OP09-086 Burgess, "by your opponent's effects").
    pub by_text_immune_to_opp_ko: bool,
    /// Passive: the card can't be removed from the field by its owner's opponent's effects (sim
    /// `CardCantBeRemovedFromFieldViaOpponentEffects` 13287).
    pub immune_to_removal: bool,
    /// K.O. the chosen cards (sim 2144): each chosen Character that isn't immune goes into the K.O.
    /// queue, which is carried out once the effect ends, unless a replacement effect keeps it.
    pub ko_card: bool,
    /// K.O. the first slot's chosen Characters whose current cost is this or less (sim 2183).
    pub ko_if_cost_x_or_less: u8,
    /// Trash every card still in the look list, in the order they lie in it (sim `TrashAllRemainingTopDeck`
    /// 18161, called at 1107).
    pub trash_top_deck: bool,
    /// The look list is emptied; its cards stay where they are (sim 819).
    pub clean_up_top_deck: bool,
    /// A Character played by this step enters rested (sim 1234, 1315, 1329, 1346).
    pub deploys_rested: bool,
    /// Passive: [Rush], attack the turn it is played, Leader included (CR 10-1-1-1).
    pub rush: bool,
    /// Show the chosen cards of the player's hand to the other player (sim 1602).
    pub reveal_card: bool,
    /// Power added to the chosen cards until the end of the next turn that isn't their owner's
    /// (sim 1800, `BuffCardToOppEnd` 10024).
    pub buff_power_to_opp_end: i32,
    /// Passive: the owner's cards that the first target matches are [Banish] while it is in force
    /// (sim `CardHasBanish` 27299), read once at the damage of a hit Leader.
    pub banish: bool,
    /// Each chosen card of the resolving player's hand goes on top of their deck, in the order
    /// chosen, the last one on top (sim 2688, `MoveHandCardToDeckTop` 22898). A card of any other
    /// area stays where it is.
    pub send_to_deck_top: bool,
    /// Added to each chosen Character's cost until the end of the next turn that isn't its
    /// owner's (sim 1742, `ChangeCardCostToOppEnd` 12903, `iCostChangeToOppEnd`).
    pub change_cost_to_opp_end: i8,
    /// The attack's target becomes each chosen Leader or Character, the last one winning (sim
    /// 1529); nothing else about the battle starts again.
    pub become_defender_character: bool,
    /// Passive: added to the cost of each of the owner's Characters that the first target
    /// matches (sim `GetCardV3AllyFieldCostChanges` 29940), the first such action of each card.
    pub ally_field_cost_change: i8,
    /// The chosen Characters can't be rested until the end of their owner's next turn (sim 1697,
    /// `bCantRest`; `CheckEndOfTurnActions` 24768 clears it).
    pub cant_rest: bool,
    /// Passive: added to the power of each of the owner's cards that the first target matches
    /// (sim `CardV3PassiveFieldBuffs` 13497), summed over every matching action.
    pub field_power_buff: i32,
    /// The resolving player adds the top card of their Life to their hand (sim 1111). Nothing
    /// with no Life.
    pub take_top_life: bool,
    /// As [`Effect::take_top_life`] for the bottom card (sim 1187), without the top card's guard.
    pub take_bottom_life: bool,
    /// 1 damage to the resolving player's opponent (sim 1130): their top Life card goes to their hand, and
    /// they win nothing from an attack (no [Banish], no [Double Attack]); with no Life the resolving
    /// player wins. A "would take damage" replacement is offered first.
    pub deal_damage: bool,
    /// The top this many cards of the resolving player's Life are turned face up (sim 1010).
    pub flip_top_life_up: u8,
    /// The cards [`Effect::send_to_top_life`] puts there lie face up (sim 2434).
    pub forced_face_up: bool,
    /// The log of [`Effect::send_to_top_life`] doesn't name the card (sim 2434, 2468): nobody is shown it.
    /// The move is the same.
    pub add_to_life_is_hidden: bool,
    /// Each chosen card goes on top of its owner's Life: from the resolving player's hand, trash or
    /// deck (the look list), or a Character of theirs from the field (sim 2426).
    pub send_to_top_life: bool,
    /// Each chosen card goes to the bottom of its owner's Life: a card of the resolving player's
    /// hand, or a Character of either player's from the field (sim 2547). Face down unless
    /// `forced_face_up`.
    pub send_to_bottom_life: bool,
    /// The resolving player trashes the top card of their Life (sim 949), after the log line, and
    /// does nothing with no Life.
    pub trash_top_life: bool,
    /// Each chosen Character may attack an active Character of the opponent's until the end of the
    /// turn (sim 2096, `CardCanAttackActive` 10352).
    pub gain_can_attack_active: bool,
    /// Read only as a passive's first step: the card has [Double Attack] while it is in force (sim
    /// `CardHasDoubleAttack` 27260).
    pub double_attack: bool,
    /// The chosen opposing Characters can't be given [Blocker] or use one until the turn ends,
    /// whatever else they have (sim 1960, `CardHasBlocker` 13682).
    pub lose_blocker: bool,
    /// The step asks one DON!! at a time, as many as the player wants, to return to the DON!! deck
    /// (sim 17410, `SelectOptionalReturnDon` 33010).
    pub optional_return_don: bool,
    /// Power added to the chosen cards until the end of their owner's turn (sim 1768, 10035).
    pub buff_power_to_owners_end: i32,
    /// The resolving player's opponent trashes this many Life cards from the top (sim 1001, 15240).
    pub trash_opp_life: u8,
    /// Passive: the card can't be blocked while it is in force (sim 10578).
    pub unblockable: bool,
    /// Not 0: in its owner's turn only, the card's action of this number is queued for the end of the turn,
    /// after the [End of Your Turn] effects (sim 2748, `tEndOfTurnActions`).
    pub queue_up_end_of_turn_action: u8,
    /// A non-empty list makes this step a choice between buttons.
    pub choices: Vec<Choice>,
}

/// Reads typed fields out of one raw settings object and records each field it
/// read as consumed, so a typed field and its coverage cannot drift apart.
pub(crate) struct Section<'a> {
    name: String,
    raw: &'a Value,
    consumed: &'a mut BTreeSet<String>,
}

impl<'a> Section<'a> {
    pub(crate) fn new(name: &str, raw: &'a Value, consumed: &'a mut BTreeSet<String>) -> Self {
        Section { name: name.to_owned(), raw, consumed }
    }

    /// The value of `field`, or `T::default()` when it is absent or does not parse.
    ///
    /// The field counts as consumed only when it is absent or parsed `Ok`. A
    /// field that is present but fails to parse stays unconsumed, so the card
    /// stays refused.
    ///
    /// Any struct type passed as `T` must have `#[serde(deny_unknown_fields)]`.
    /// Otherwise a struct that omits some inner field parses `Ok`, and the whole
    /// field would count as handled while that inner field is silently dropped.
    pub(crate) fn take<T: DeserializeOwned + Default>(&mut self, field: &str) -> T {
        let slot = match self.raw {
            Value::Object(map) => map.get(field),
            Value::Null => None,
            _ => return T::default(),
        };
        let parsed = match slot {
            None => Some(T::default()),
            Some(v) => serde_json::from_value(v.clone()).ok(),
        };
        match parsed {
            Some(value) => {
                self.consumed.insert(format!("{}.{field}", self.name));
                value
            }
            None => T::default(),
        }
    }

    /// The object under `key` as a nested section named `<name>.<key>`.
    // No typed object field yet (`GrantEffect` arrives later); its tests use it.
    #[allow(dead_code)]
    pub(crate) fn child(&mut self, key: &str) -> Section<'_> {
        let raw = self.raw.get(key).unwrap_or(&Value::Null);
        Section { name: format!("{}.{key}", self.name), raw, consumed: &mut *self.consumed }
    }

    /// Runs `f` on each element of the list under `key`, as nested sections named `<name>.<key>`.
    pub(crate) fn children<T>(&mut self, key: &str, mut f: impl FnMut(&mut Section) -> T) -> Vec<T> {
        let name = format!("{}.{key}", self.name);
        array(self.raw.get(key))
            .iter()
            .map(|raw| f(&mut Section { name: name.clone(), raw, consumed: &mut *self.consumed }))
            .collect()
    }
}

impl Proc {
    fn from_raw(s: &mut Section) -> Self {
        Proc {
            passive: s.take("Passive"),
            trigger: s.take("Trigger"),
            on_play: s.take("OnPlay"),
            activate_main: s.take("ActivateMain"),
            on_attack: s.take("OnAttack"),
            on_opponent_attack: s.take("OnOpponentAttack"),
            on_ko: s.take("OnKO"),
            counter: s.take("Counter"),
            my_leader_attacks: s.take("MyLeaderAttacks"),
            my_leader_attacked: s.take("MyLeaderAttacked"),
            your_turn: s.take("YourTurn"),
            opponent_turn: s.take("OpponentTurn"),
            once_per_turn: s.take("OncePerTurn"),
            hand_x_or_less: s.take("HandXOrLess"),
            available_don: s.take("AvailableDon"),
            don_x: s.take("DonX"),
            leader_name_required: s.take("LeaderNameRequired"),
            leader_category_required: s.take("LeaderCategoryRequired"),
            cost_x_or_more_exists: s.take("CostXOrMoreExists"),
            opp_char_base_x_or_more: s.take("OppCharBaseXOrMore"),
            first_turn_only: s.take("FirstTurnOnly"),
            active: s.take("Active"),
            rested: s.take("Rested"),
            end_of_turn: s.take("EndOfTurn"),
            my_don_is_returned: s.take("MyDonIsReturned"),
            ally_base_cost_or_more: s.take("AllyBaseCostOrMore"),
            ally_cost_count: s.take("AllyCostCount"),
            ally_cost_or_more: s.take("AllyCostOrMore"),
            trash_x_or_more: s.take("TrashXOrMore"),
            life_x_or_more: s.take("LifeXOrMore"),
            life_x_or_less: s.take("LifeXOrLess"),
            facedown_life: s.take("FacedownLife"),
            field_is_only_counterless: s.take("FieldIsOnlyCounterless"),
            my_hand_trashed: s.take("MyHandTrashed"),
            hand_sent_to_trash_my_leader_effect: s.take("HandSentToTrashMyLeaderEffect"),
            on_ko_effect_only: s.take("OnKOEffectOnly"),
            name_in_your_deploy: s.take("NameInYourDeploy"),
            self_attached_don: s.take("SelfAttachedDon"),
            only_opp_actions: s.take("OnlyOppActions"),
            pre_trash: s.take("PreTrash"),
            pre_bounce: s.take("PreBounce"),
            pre_deck_bottom: s.take("PreDeckBottom"),
            pre_send_to_top_life: s.take("PreSendToTopLife"),
            pre_send_to_bottom_life: s.take("PreSendToBottomLife"),
            pre_ko_effect_only: s.take("PreKOEffectOnly"),
            pre_ko: s.take("PreKO"),
            pre_ally_trash: s.take("PreAllyTrash"),
            pre_ally_bounce: s.take("PreAllyBounce"),
            pre_ally_deck_bottom: s.take("PreAllyDeckBottom"),
            pre_ally_send_to_top_life: s.take("PreAllySendToTopLife"),
            pre_ally_send_to_bottom_life: s.take("PreAllySendToBottomLife"),
            pre_ally_ko_effect_only: s.take("PreAllyKOEffectOnly"),
            pre_ally_category: s.take("PreAllyCategory"),
            self_rested_characters: s.take("SelfRestedCharacters"),
            cost_zero_or_x_or_more_exists: s.take("CostZeroOrXOrMoreExists"),
            cost_zero_exists: s.take("CostZeroExists"),
            by_text_opp_cost_zero_exists: s.take("ByTextOppCostZeroExists"),
            by_text_opp_two_base_cost_or_more: s.take("ByTextOppTwoBaseCostOrMore"),
            don_x_less_than_opp: s.take("DonXLessThanOpp"),
            don_x_or_less: s.take("DonXOrLess"),
            on_rest: s.take("OnRest"),
            power_x_or_more: s.take("PowerXOrMore"),
            hand_x_or_more: s.take("HandXOrMore"),
            pre_ally_original_power_or_lower: s.take("PreAllyOriginalPowerOrLower"),
            by_text_activates_on_play: s.take("ByTextActivatesOnPlay"),
            leader_color_count_or_more: s.take("LeaderColorCountOrMore"),
            leader_strike_type_required: s.take("LeaderStrikeTypeRequired"),
            your_character_matching_target_k_od: s.take("YourCharacterMatchingTargetKOd"),
            queued_end_of_turn: s.take("QueuedEndOfTurn"),
            pre_take_damage: s.take("PreTakeDamage"),
        }
    }

    /// A replacement effect of the kinds typed here (sim `ActV3Proc.IsReplacementEffect`).
    pub fn is_replacement(&self) -> bool {
        self.pre_trash
            || self.pre_bounce
            || self.pre_deck_bottom
            || self.pre_send_to_top_life
            || self.pre_send_to_bottom_life
            || self.pre_ko_effect_only
            || self.pre_ko
            || self.pre_ally_trash
            || self.pre_ally_bounce
            || self.pre_ally_deck_bottom
            || self.pre_ally_send_to_top_life
            || self.pre_ally_send_to_bottom_life
            || self.pre_ally_ko_effect_only
            || self.pre_take_damage
    }
}

impl Step {
    /// How many lists of chosen cards the step keeps: one per target, and one for the Character
    /// that makes room for a card that plays itself (sim 32034 adds that list when it is asked).
    pub fn slots(&self) -> usize {
        self.targets.len().max(usize::from(self.effect.deploy_self))
    }
}

impl Details {
    fn from_raw(s: &mut Section) -> Self {
        Details {
            required: s.take("Required"),
            no_cancel: s.take("NoCancel"),
            confirm_action: s.take("ConfirmAction"),
            end_after_step: s.take("EndAfterStep"),
            full_targets_required: s.take("FullTargetsRequired"),
            has_previous_targets: s.take("HasPreviousTargets"),
            hand_x_or_less: s.take("HandXOrLess"),
            hand_x_or_more: s.take("HandXOrMore"),
            opp_hand_x_or_more: s.take("OppHandXOrMore"),
            leader_name_required: s.take("LeaderNameRequired"),
            leader_category_required: s.take("LeaderCategoryRequired"),
            ally_name_not_in_play: s.take("AllyNameNotInPlay"),
            trash_x_or_more: s.take("TrashXOrMore"),
            available_don: s.take("AvailableDon"),
            life_x_or_less: s.take("LifeXOrLess"),
            life_x_or_more: s.take("LifeXOrMore"),
            opp_life_x_or_less: s.take("OppLifeXOrLess"),
            board_less_than_cost_x: s.take("BoardLessThanCostX"),
            top_deck_count_or_more: s.take("TopDeckCountOrMore"),
            top_deck_has_category: s.take("TopDeckHasCategory"),
            don_x_or_more: s.take("DonXOrMore"),
            less_or_eq_don: s.take("LessOrEqDon"),
            category_in_play_required: s.take("CategoryInPlayRequired"),
            category_in_play_count: s.take("CategoryInPlayCount"),
            field_is_only_category: s.take("FieldIsOnlyCategory"),
            leader_color_count_or_more: s.take("LeaderColorCountOrMore"),
            self_rested_characters: s.take("SelfRestedCharacters"),
            opp_power_x_or_more: s.take("OppPowerXOrMore"),
            can_use_on_plays: s.take("CanUseOnPlays"),
            facedown_life: s.take("FacedownLife"),
            ally_cost_or_more: s.take("AllyCostOrMore"),
            character_cost_x_or_more: s.take("CharacterCostXOrMore"),
            less_than_x_available_don: s.take("LessThanXAvailableDon"),
        }
    }
}

impl Target {
    fn from_raw(s: &mut Section) -> Self {
        Target {
            target_count: s.take("TargetCount"),
            hand_card: s.take("HandCard"),
            deployed_character: s.take("DeployedCharacter"),
            leader: s.take("Leader"),
            trash_card: s.take("TrashCard"),
            top_deck_card: s.take("TopDeckCard"),
            friendly_only: s.take("FriendlyOnly"),
            enemy_only: s.take("EnemyOnly"),
            auto_self: s.take("AutoSelf"),
            auto_all_matching_targets: s.take("AutoAllMatchingTargets"),
            auto_copy_previous_targets: s.take("AutoCopyPreviousTargets"),
            cost_or_less: s.take("CostOrLess"),
            cost_or_more: s.take("CostOrMore"),
            cost_zero: s.take("CostZero"),
            original_cost_or_less: s.take("OriginalCostOrLess"),
            original_cost_or_more: s.take("OriginalCostOrMore"),
            by_text_categories_leader_only: s.take("ByTextCategoriesLeaderOnly"),
            combined_cost_x_or_less: s.take("CombinedCostXOrLess"),
            only_categories: s.take("OnlyCategories"),
            only_colors: s.take("OnlyColors"),
            only_names: s.take("OnlyNames"),
            not_names: s.take("NotNames"),
            only_types: s.take("OnlyTypes"),
            no_duplicate_names: s.take("NoDuplicateNames"),
            second_cost_or_less_check_prev_target: s.take("SecondCostOrLessCheckPrevTarget"),
            power_x_or_less: s.take("PowerXOrLess"),
            active_only: s.take("ActiveOnly"),
            rested_only: s.take("RestedOnly"),
            stage_card: s.take("StageCard"),
            don_area_card: s.take("DonAreaCard"),
            attached_don: s.take("AttachedDon"),
            original_power_x_or_less: s.take("OriginalPowerXOrLess"),
            power_x_or_more: s.take("PowerXOrMore"),
            has_trigger: s.take("HasTrigger"),
            not_self: s.take("NotSelf"),
            name_overrides: s.take("NameOverrides"),
            require_previous_targets: s.take("RequirePreviousTargets"),
            cost_don_or_less: s.take("CostDonOrLess"),
            override_ui_target_count: s.take("OverrideUITargetCount"),
            only_strike_types: s.take("OnlyStrikeTypes"),
            power_zero: s.take("PowerZero"),
            by_text_power_is_zero: s.take("ByTextPowerIsZero"),
            has_blocker: s.take("HasBlocker"),
            original_power_x_or_more: s.take("OriginalPowerXOrMore"),
            not_blocker: s.take("NotBlocker"),
        }
    }

    /// One entry of a step's `targetOverrides`, with the only fields the 1.46b card that is built reads
    /// there (ST32-001). Any other field is left unconsumed, so its card stays refused.
    fn from_override(s: &mut Section) -> Self {
        Target {
            target_count: s.take("TargetCount"),
            friendly_only: s.take("FriendlyOnly"),
            active_only: s.take("ActiveOnly"),
            leader: s.take("Leader"),
            only_strike_types: s.take("OnlyStrikeTypes"),
            ..Target::default()
        }
    }
}

impl Effect {
    /// The buttons of a choice that the card's words offer, with their numbers.
    pub fn offered_choices(&self) -> impl Iterator<Item = (usize, &Choice)> {
        self.choices.iter().enumerate().filter(|(_, c)| !c.by_text_not_offered)
    }

    fn from_raw(s: &mut Section) -> Self {
        let choices = s.children("Choices", |c| Choice {
            button_text: c.take("ButtonText"),
            jump_to_step: c.take("JumpToStep"),
            by_text_not_offered: c.take("ByTextNotOffered"),
        });
        // The list itself is a setting too; each choice's fields were taken just above.
        let _: Vec<Value> = s.take("Choices");
        Effect {
            blocker: s.take("Blocker"),
            end_combat: s.take("EndCombat"),
            rush_characters: s.take("RushCharacters"),
            passive_cost_change: s.take("PassiveCostChange"),
            passive_power_change: s.take("PassivePowerChange"),
            passive_cant_attack: s.take("PassiveCantAttack"),
            hand_cost_change: s.take("HandCostChange"),
            hand_counter_change: s.take("HandCounterChange"),
            opponent_can_only_attack_my_name: s.take("OpponentCanOnlyAttackMyName"),
            start_top_deck: s.take("StartTopDeck"),
            reveal_top_deck_to_opponent: s.take("RevealTopDeckToOpponent"),
            start_top_deck_from_trash: s.take("StartTopDeckFromTrash"),
            don_tap: s.take("DonTap"),
            draw_cards: s.take("DrawCards"),
            mill_deck: s.take("MillDeck"),
            gain_rested_don: s.take("GainRestedDon"),
            cant_play_any_characters_to_field: s.take("CantPlayAnyCharactersToField"),
            trash_self: s.take("TrashSelf"),
            rest_self: s.take("RestSelf"),
            deploy_self: s.take("DeploySelf"),
            deploy_character: s.take("DeployCharacter"),
            attach_rested_don: s.take("AttachRestedDon"),
            rest: s.take("Rest"),
            cant_attack: s.take("CantAttack"),
            buff_power: s.take("BuffPower"),
            buff_combat_power: s.take("BuffCombatPower"),
            buff_combat_x_per_prev_targets: s.take("BuffCombatXPerPrevTargets"),
            gain_unblockable: s.take("GainUnblockable"),
            by_text_this_battle: s.take("ByTextThisBattle"),
            silence: s.take("Silence"),
            trash_card: s.take("TrashCard"),
            send_to_hand: s.take("SendToHand"),
            send_to_deck_bottom: s.take("SendToDeckBottom"),
            force_opponent: s.take("ForceOpponent"),
            top_deck_to_deck_bottom: s.take("TopDeckToDeckBottom"),
            top_deck_to_deck_top: s.take("TopDeckToDeckTop"),
            field_cant_attack: s.take("FieldCantAttack"),
            set_base_power: s.take("SetBasePower"),
            change_cost: s.take("ChangeCost"),
            silence_to_owners_end: s.take("SilenceToOwnersEnd"),
            gain_banish: s.take("GainBanish"),
            gain_double_attack: s.take("GainDoubleAttack"),
            gain_blocker_to_opp_end: s.take("GainBlockerToOppEnd"),
            no_on_plays: s.take("NoOnPlays"),
            opp_no_on_play_to_turn_end: s.take("OppNoOnPlayToTurnEnd"),
            passive_1k_per_x_trash: s.take("Passive1KPerXTrash"),
            immune_to_noncombat: s.take("ImmuneToNoncombat"),
            by_text_immune_to_opp_ko: s.take("ByTextImmuneToOppKo"),
            immune_to_removal: s.take("ImmuneToRemoval"),
            ko_card: s.take("KOCard"),
            ko_if_cost_x_or_less: s.take("KOIfCostXOrLess"),
            trash_top_deck: s.take("TrashTopDeck"),
            clean_up_top_deck: s.take("CleanUpTopDeck"),
            deploys_rested: s.take("DeploysRested"),
            gain_rush: s.take("GainRush"),
            don_minus: s.take("DonMinus"),
            heal: s.take("Heal"),
            gain_active_don: s.take("GainActiveDon"),
            freeze: s.take("Freeze"),
            activate: s.take("Activate"),
            rush: s.take("Rush"),
            reveal_card: s.take("RevealCard"),
            buff_power_to_opp_end: s.take("BuffPowerToOppEnd"),
            banish: s.take("Banish"),
            send_to_deck_top: s.take("SendToDeckTop"),
            change_cost_to_opp_end: s.take("ChangeCostToOppEnd"),
            become_defender_character: s.take("BecomeDefenderCharacter"),
            ally_field_cost_change: s.take("AllyFieldCostChange"),
            cant_rest: s.take("CantRest"),
            field_power_buff: s.take("FieldPowerBuff"),
            take_top_life: s.take("TakeTopLife"),
            take_bottom_life: s.take("TakeBottomLife"),
            deal_damage: s.take("DealDamage"),
            flip_top_life_up: s.take("FlipTopLifeUp"),
            forced_face_up: s.take("ForcedFaceUp"),
            add_to_life_is_hidden: s.take("AddToLifeIsHidden"),
            send_to_top_life: s.take("SendToTopLife"),
            send_to_bottom_life: s.take("SendToBottomLife"),
            trash_top_life: s.take("TrashTopLife"),
            gain_can_attack_active: s.take("GainCanAttackActive"),
            double_attack: s.take("DoubleAttack"),
            lose_blocker: s.take("LoseBlocker"),
            optional_return_don: s.take("OptionalReturnDon"),
            buff_power_to_owners_end: s.take("BuffPowerToOwnersEnd"),
            trash_opp_life: s.take("TrashOppLife"),
            unblockable: s.take("Unblockable"),
            queue_up_end_of_turn_action: s.take("QueueUpEndOfTurnAction"),
            choices,
        }
    }
}

fn array(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The typed action and the settings it could not consume.
pub fn convert(raw_action: &Value) -> (Action, BTreeSet<String>) {
    let mut consumed = BTreeSet::new();
    let null = Value::Null;
    let mut action = Section::new("action", raw_action, &mut consumed);
    let desc = action.take("InternalDesc");
    let temp = action.take("temp");
    let proc = Proc::from_raw(&mut Section::new("proc", raw_action.get("proc").unwrap_or(&null), &mut consumed));
    let mut steps = Vec::new();
    for step in array(raw_action.get("steps")) {
        let details = Details::from_raw(&mut Section::new("details", step.get("details").unwrap_or(&null), &mut consumed));
        let targets = array(step.get("target"))
            .iter()
            .map(|t| Target::from_raw(&mut Section::new("target", t, &mut consumed)))
            .collect();
        let target_overrides = array(step.get("targetOverrides"))
            .iter()
            .map(|t| Target::from_override(&mut Section::new("targetOverrides", t, &mut consumed)))
            .collect();
        let effect = Effect::from_raw(&mut Section::new("effect", step.get("effect").unwrap_or(&null), &mut consumed));
        steps.push(Step { details, targets, target_overrides, effect });
    }
    let unconsumed = settings_of(raw_action).difference(&consumed).cloned().collect();
    (Action { desc, temp, proc, steps }, unconsumed)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::testing::test_db;

    #[derive(Debug, Default, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Draw {
        count: u8,
    }

    fn wrong_shape() -> Value {
        json!({
            "proc": {},
            "steps": [{
                "details": {}, "target": [], "targetOverrides": [],
                "effect": {"DrawCards": {"count": 2, "from": "deck"}}
            }]
        })
    }

    #[test]
    fn take_wrong_shape_leaves_setting_unsupported() {
        let raw = wrong_shape();
        let card = json!({"cardDefinition": {"cardType": 1, "actionV3s": [raw]}});
        let db = test_db(&format!("T-001\t{card}\n"));
        assert!(db.def(db.idx("T-001").unwrap()).unsupported.contains("effect.DrawCards"));

        let effect = &raw["steps"][0]["effect"];
        let mut consumed = BTreeSet::new();
        let draw: Draw = Section::new("effect", effect, &mut consumed).take("DrawCards");
        assert_eq!(draw, Draw::default());
        assert!(!consumed.contains("effect.DrawCards"));

        let ok = json!({"DrawCards": {"count": 2}, "Absent": null});
        let draw: Draw = Section::new("effect", &ok, &mut consumed).take("DrawCards");
        let _: Draw = Section::new("effect", &ok, &mut consumed).take("NotThere");
        assert_eq!(draw, Draw { count: 2 });
        assert!(consumed.contains("effect.DrawCards") && consumed.contains("effect.NotThere"));
    }

    #[derive(Debug, Default, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Jump(i32);

    #[test]
    fn child_section_consumes_nested_choice_fields() {
        let effect = json!({"Choices": [
            {"ButtonText": "a", "JumpToStep": 4},
            {"ButtonText": "b", "JumpToStep": 2, "Weight": 9}
        ]});
        let raw = json!({"proc": {}, "steps": [{"details": {}, "target": [], "targetOverrides": [], "effect": effect}]});
        let mut consumed = BTreeSet::new();
        let jumps: Vec<Jump> = Section::new("effect", &effect, &mut consumed)
            .children("Choices", |choice| choice.take("JumpToStep"));
        assert_eq!(jumps, [Jump(4), Jump(2)]);
        assert!(consumed.contains("effect.Choices.JumpToStep"));
        let grant = json!({"GrantEffect": {"rid": 7}});
        let rid: Jump = Section::new("effect", &grant, &mut consumed).child("GrantEffect").take("rid");
        assert_eq!(rid, Jump(7));
        assert!(consumed.contains("effect.GrantEffect.rid"));
        let left: Vec<_> = settings_of(&raw).difference(&consumed).cloned().collect();
        assert_eq!(left, ["effect.Choices", "effect.Choices.Weight"]);
    }

    #[test]
    fn taking_a_field_marks_only_that_setting_consumed() {
        let raw = json!({"OnPlay": true, "OncePerTurn": true});
        let mut consumed = BTreeSet::new();
        let on_play: bool = Section::new("proc", &raw, &mut consumed).take("OnPlay");
        assert!(on_play);
        let left: Vec<_> = ["proc.OnPlay", "proc.OncePerTurn"]
            .into_iter()
            .filter(|s| !consumed.contains(*s))
            .collect();
        assert_eq!(left, ["proc.OncePerTurn"]);
    }

    /// The Task 6 settings, each with a non-default value, on one action: nothing is left over.
    #[test]
    fn effect_flow_settings_are_typed() {
        let raw = json!({
            "proc": {"OnPlay": true, "ActivateMain": true, "OnAttack": true, "OnOpponentAttack": true,
                "OnKO": true, "Counter": true, "MyLeaderAttacks": true, "MyLeaderAttacked": true,
                "YourTurn": true, "OpponentTurn": true, "OncePerTurn": true, "HandXOrLess": 5,
                "AvailableDon": 3, "LeaderNameRequired": ["Buggy"], "LeaderCategoryRequired": [156]},
            "steps": [{
                "details": {"Required": true, "NoCancel": true, "ConfirmAction": true, "EndAfterStep": true,
                    "FullTargetsRequired": [0], "HasPreviousTargets": true, "HandXOrLess": 5,
                    "HandXOrMore": 1, "OppHandXOrMore": 9, "AvailableDon": 1, "BoardLessThanCostX": 5,
                    "TopDeckCountOrMore": 1, "TopDeckHasCategory": [156]},
                "target": [{"TargetCount": 1, "HandCard": true, "DeployedCharacter": true, "Leader": true,
                    "TrashCard": true, "TopDeckCard": true, "FriendlyOnly": true, "EnemyOnly": true,
                    "AutoSelf": true, "AutoAllMatchingTargets": true, "CostOrLess": 6, "CostOrMore": 3,
                    "CostZero": true, "OriginalCostOrLess": 6, "CombinedCostXOrLess": 9,
                    "OnlyCategories": [137], "OnlyColors": [2], "OnlyNames": ["Kyo"], "NotNames": ["Kyo"],
                    "OnlyTypes": [1, 3], "NoDuplicateNames": true, "SecondCostOrLessCheckPrevTarget": true}],
                "effect": {"DrawCards": 2, "TrashCard": true, "DeployCharacter": true, "SendToHand": true,
                    "StartTopDeckFromTrash": true,
                    "Choices": [{"ButtonText": "a", "JumpToStep": 3}]}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let step = &action.steps[0];
        assert_eq!(action.proc.leader_category_required, [156]);
        assert_eq!(step.details.full_targets_required, [0]);
        assert_eq!(step.targets[0].only_types, [1, 3]);
        assert_eq!(step.effect.choices, [Choice { button_text: "a".into(), jump_to_step: 3, by_text_not_offered: false }]);
        assert_eq!(step.effect.draw_cards, 2);
    }

    /// The Task 7 effect settings, each with a non-default value: nothing is left over.
    #[test]
    fn effect_action_settings_are_typed() {
        let raw = json!({
            "proc": {},
            "steps": [{
                "details": {}, "target": [],
                "effect": {"StartTopDeck": 4, "RevealTopDeckToOpponent": true, "DonTap": 5,
                    "CantPlayAnyCharactersToField": true, "TrashSelf": true, "RestSelf": true,
                    "CantAttack": true, "BuffPower": -3000, "BuffCombatPower": 2000,
                    "GainUnblockable": true, "Silence": true, "SendToDeckBottom": true,
                    "ForceOpponent": true, "TopDeckToDeckBottom": true, "TopDeckToDeckTop": true,
                    "FieldCantAttack": true, "GrantEffect": {"rid": -2}}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let e = &action.steps[0].effect;
        assert_eq!((e.start_top_deck, e.don_tap, e.buff_power, e.buff_combat_power), (4, 5, -3000, 2000));
        assert!(e.reveal_top_deck_to_opponent && e.force_opponent && e.field_cant_attack);
    }

    /// The Task 8 settings, each with a non-default value: nothing is left over.
    #[test]
    fn passive_and_replacement_settings_are_typed() {
        let raw = json!({
            "temp": true,
            "proc": {"Passive": true, "HandXOrLess": 5, "YourTurn": true, "OpponentTurn": true,
                "LeaderNameRequired": ["Buggy"], "LeaderCategoryRequired": [31], "Active": true,
                "Rested": true, "AllyBaseCostOrMore": 5, "AllyCostCount": 2,
                "FieldIsOnlyCounterless": true, "MyHandTrashed": true, "OnlyOppActions": true,
                "PreTrash": true, "PreBounce": true, "PreDeckBottom": true, "PreSendToTopLife": true,
                "PreSendToBottomLife": true, "PreKOEffectOnly": true, "PreAllyTrash": true,
                "PreAllyBounce": true, "PreAllyDeckBottom": true, "PreAllySendToTopLife": true,
                "PreAllySendToBottomLife": true, "PreAllyKOEffectOnly": true, "PreAllyCategory": [137]},
            "steps": [{"details": {}, "target": [], "effect": {"Blocker": true, "RushCharacters": true,
                "PassiveCostChange": 1, "PassivePowerChange": 5000, "PassiveCantAttack": true,
                "HandCostChange": -3, "HandCounterChange": 2000, "OpponentCanOnlyAttackMyName": true}}]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        assert!(action.temp && action.proc.is_replacement());
        assert_eq!((action.proc.hand_x_or_less, action.proc.ally_cost_count), (5, 2));
        assert_eq!(action.proc.pre_ally_category, [137]);
        let e = &action.steps[0].effect;
        assert_eq!((e.passive_cost_change, e.hand_cost_change, e.hand_counter_change), (1, -3, 2000));
    }

    /// The Task 4 conditions, each with a non-default value: nothing is left over.
    #[test]
    fn condition_settings_are_typed() {
        let raw = json!({
            "proc": {"CostXOrMoreExists": 12, "OppCharBaseXOrMore": 8000, "FirstTurnOnly": true},
            "steps": [{
                "details": {"LeaderNameRequired": ["Buggy"], "LeaderCategoryRequired": [28], "TrashXOrMore": 10,
                    "AllyNameNotInPlay": ["Van Augur"]},
                "target": [], "effect": {}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let p = &action.proc;
        assert_eq!(
            (p.cost_x_or_more_exists, p.opp_char_base_x_or_more, p.first_turn_only),
            (12, 8000, true)
        );
        let d = &action.steps[0].details;
        assert_eq!(d.leader_name_required, ["Buggy"]);
        assert_eq!(d.leader_category_required, [28]);
        assert_eq!(d.trash_x_or_more, 10);
        assert_eq!(d.ally_name_not_in_play, ["Van Augur"]);
    }

    /// The Task 5 settings, each with a non-default value: nothing is left over.
    #[test]
    fn lasting_effect_settings_are_typed() {
        let raw = json!({
            "proc": {"Passive": true},
            "steps": [{
                "details": {}, "target": [],
                "effect": {"SetBasePower": 7000, "ChangeCost": -2, "SilenceToOwnersEnd": true,
                    "GainBanish": true, "GainDoubleAttack": true, "GainBlockerToOppEnd": true,
                    "NoOnPlays": true, "OppNoOnPlayToTurnEnd": true, "Passive1KPerXTrash": 4,
                    "ImmuneToNoncombat": true, "ImmuneToRemoval": true,
                    "GrantEffect": {"rid": -2}}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let e = &action.steps[0].effect;
        assert_eq!((e.set_base_power, e.change_cost, e.passive_1k_per_x_trash), (7000, -2, 4));
        assert!(e.silence_to_owners_end && e.gain_banish && e.gain_double_attack);
        assert!(e.gain_blocker_to_opp_end && e.no_on_plays && e.opp_no_on_play_to_turn_end);
        assert!(e.immune_to_noncombat && e.immune_to_removal);
    }

    /// The Task 6 settings, each with a non-default value: nothing is left over.
    #[test]
    fn step_action_settings_are_typed() {
        let raw = json!({
            "proc": {"HandSentToTrashMyLeaderEffect": true},
            "steps": [{
                "details": {},
                "target": [{"AutoCopyPreviousTargets": true}],
                "effect": {"KOCard": true, "KOIfCostXOrLess": 4, "TrashTopDeck": true,
                    "CleanUpTopDeck": true, "DeploysRested": true, "GrantEffect": {"rid": -2}}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        assert!(action.proc.hand_sent_to_trash_my_leader_effect);
        assert!(action.steps[0].targets[0].auto_copy_previous_targets);
        let e = &action.steps[0].effect;
        assert!(e.ko_card && e.trash_top_deck && e.clean_up_top_deck && e.deploys_rested);
        assert_eq!(e.ko_if_cost_x_or_less, 4);
    }

    /// The wave 1 conditions, each with a non-default value: nothing is left over.
    #[test]
    fn wave_1_condition_settings_are_typed() {
        let raw = json!({
            "proc": {"OnKO": true, "DonX": 2},
            "steps": [{"details": {"LifeXOrLess": 2}, "target": [], "effect": {}}]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        assert_eq!(action.proc.don_x, 2);
        assert_eq!(action.steps[0].details.life_x_or_less, 2);
    }

    /// The wave 1 target settings, each with a non-default value: nothing is left over.
    #[test]
    fn wave_1_target_settings_are_typed() {
        let raw = json!({
            "proc": {},
            "steps": [{
                "details": {},
                "target": [{"PowerXOrLess": 4000, "ActiveOnly": true, "RestedOnly": true}],
                "effect": {}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let t = &action.steps[0].targets[0];
        assert_eq!(t.power_x_or_less, 4000);
        assert!(t.active_only && t.rested_only);
    }

    /// The eleven settings of wave 3, each with a non-default value: nothing is left over.
    #[test]
    fn wave_3_settings_are_typed() {
        let raw = json!({
            "proc": {"Passive": true},
            "steps": [{
                "details": {"DonXOrMore": 7, "LessOrEqDon": true},
                "target": [{"OriginalPowerXOrLess": 6000, "PowerXOrMore": 8000, "HasTrigger": true,
                    "NotSelf": true, "NameOverrides": ["Sanji", "Zoro"], "RequirePreviousTargets": true}],
                "effect": {"Rush": true, "RevealCard": true, "BuffPowerToOppEnd": 2000}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let step = &action.steps[0];
        assert_eq!((step.details.don_x_or_more, step.details.less_or_eq_don), (7, true));
        let t = &step.targets[0];
        assert_eq!((t.original_power_x_or_less, t.power_x_or_more), (6000, 8000));
        assert!(t.has_trigger && t.not_self && t.require_previous_targets);
        assert_eq!(t.name_overrides, ["Sanji", "Zoro"]);
        assert!(step.effect.rush && step.effect.reveal_card);
        assert_eq!(step.effect.buff_power_to_opp_end, 2000);
    }

    /// The ten settings of wave 4, each with a non-default value: nothing is left over.
    #[test]
    fn wave_4_settings_are_typed() {
        let raw = json!({
            "proc": {"Passive": true, "TrashXOrMore": 7, "AllyCostOrMore": 8, "LifeXOrMore": 4},
            "steps": [{
                "details": {},
                "target": [],
                "effect": {"Banish": true, "SendToDeckTop": true, "ChangeCostToOppEnd": 2,
                    "BecomeDefenderCharacter": true, "AllyFieldCostChange": -1, "CantRest": true,
                    "FieldPowerBuff": 1000}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let p = &action.proc;
        assert_eq!((p.trash_x_or_more, p.ally_cost_or_more, p.life_x_or_more), (7, 8, 4));
        let e = &action.steps[0].effect;
        assert!(e.banish && e.send_to_deck_top && e.become_defender_character && e.cant_rest);
        assert_eq!((e.change_cost_to_opp_end, e.ally_field_cost_change, e.field_power_buff), (2, -1, 1000));
    }

    /// The ten settings of wave 5, each with a non-default value: nothing is left over.
    #[test]
    fn wave_5_settings_are_typed() {
        let raw = json!({
            "proc": {"LifeXOrLess": 2, "FacedownLife": 1},
            "steps": [{
                "details": {"LifeXOrMore": 1, "OppLifeXOrLess": 3},
                "target": [{"CostDonOrLess": true}],
                "effect": {"TakeTopLife": true, "TakeBottomLife": true, "FlipTopLifeUp": 2,
                    "ForcedFaceUp": true, "SendToTopLife": true}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        assert_eq!((action.proc.life_x_or_less, action.proc.facedown_life), (2, 1));
        let step = &action.steps[0];
        assert_eq!((step.details.life_x_or_more, step.details.opp_life_x_or_less), (1, 3));
        assert!(step.targets[0].cost_don_or_less);
        let e = &step.effect;
        assert!(e.take_top_life && e.take_bottom_life && e.forced_face_up && e.send_to_top_life);
        assert_eq!(e.flip_top_life_up, 2);
    }

    /// The setting of ours that `engine/cards/by-text.jsonl` writes on a button: typed, and it leaves
    /// the button out of the offered ones without moving the numbers of the others.
    #[test]
    fn a_button_the_words_do_not_offer_is_typed_and_keeps_its_number() {
        let raw = json!({
            "steps": [{
                "effect": {"Choices": [
                    {"ButtonText": "ButtonChoiceType.TakeBottomLife", "JumpToStep": 1, "ByTextNotOffered": true},
                    {"ButtonText": "ButtonChoiceType.TakeTopLife", "JumpToStep": 3}
                ]}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let e = &action.steps[0].effect;
        assert_eq!(e.choices.len(), 2);
        let offered: Vec<usize> = e.offered_choices().map(|(i, _)| i).collect();
        assert_eq!(offered, [1], "the top button, with its own number");
    }

    /// The fourteen settings of wave 6, each with a non-default value: nothing is left over.
    #[test]
    fn wave_6_settings_are_typed() {
        let raw = json!({
            "proc": {"PreKO": true, "OnKOEffectOnly": true, "NameInYourDeploy": ["Sabo"], "SelfAttachedDon": 2},
            "steps": [{
                "details": {"CategoryInPlayRequired": [27, 121], "CategoryInPlayCount": 2,
                    "FieldIsOnlyCategory": [94], "LeaderColorCountOrMore": 2, "CharacterCostXOrMore": 8},
                "target": [{"OriginalPowerXOrMore": 7000}],
                "effect": {"DoubleAttack": true, "SendToBottomLife": true, "TrashTopLife": true,
                    "GainCanAttackActive": true}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let p = &action.proc;
        assert!(p.pre_ko && p.on_ko_effect_only && p.is_replacement());
        assert_eq!((p.name_in_your_deploy.as_slice(), p.self_attached_don), (["Sabo".to_owned()].as_slice(), 2));
        let step = &action.steps[0];
        let d = &step.details;
        assert_eq!((d.category_in_play_required.as_slice(), d.category_in_play_count), ([27, 121].as_slice(), 2));
        assert_eq!(d.field_is_only_category, [94]);
        assert_eq!((d.leader_color_count_or_more, d.character_cost_x_or_more), (2, 8));
        assert_eq!(step.targets[0].original_power_x_or_more, 7000);
        let e = &step.effect;
        assert!(e.double_attack && e.send_to_bottom_life && e.trash_top_life && e.gain_can_attack_active);
    }

    /// The wave 1 DON!! effects, each with a non-default value: nothing is left over.
    #[test]
    fn wave_1_don_effects_are_typed() {
        let raw = json!({
            "proc": {},
            "steps": [{"details": {}, "target": [], "effect": {"GainRestedDon": 2, "AttachRestedDon": true, "MillDeck": 3, "Rest": true, "DeploySelf": true}}]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let e = &action.steps[0].effect;
        assert_eq!((e.gain_rested_don, e.mill_deck), (2, 3));
        assert!(e.attach_rested_don && e.rest && e.deploy_self);
    }

    #[test]
    fn passive_blocker_action_is_fully_supported() {
        let raw = json!({
            "proc": {"Passive": true},
            "steps": [{"details": {}, "target": [], "targetOverrides": [], "effect": {"Blocker": true}}]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        assert!(action.proc.passive && !action.proc.trigger);
        assert!(action.steps[0].effect.blocker);

        let card = json!({"cardDefinition": {"cardType": 1, "actionV3s": [raw]}});
        let db = test_db(&format!("T-001\t{card}\n"));
        assert!(db.def(db.idx("T-001").unwrap()).unsupported.is_empty());
    }

    #[test]
    fn trigger_with_no_effect_is_supported_but_one_with_an_untyped_effect_is_not() {
        let bare = json!({"proc": {"Trigger": true}, "steps": []});
        let (action, unsupported) = convert(&bare);
        assert!(unsupported.is_empty() && action.proc.trigger);

        let ko = json!({
            "proc": {"Trigger": true},
            "steps": [{"details": {}, "target": [], "effect": {"WinTheGame": true}}]
        });
        let (_, unsupported) = convert(&ko);
        assert_eq!(unsupported, BTreeSet::from(["effect.WinTheGame".to_owned()]));
    }

    #[test]
    fn convert_reports_every_untyped_setting() {
        let raw = json!({
            "InternalDesc": "SEARCHER",
            "proc": {"OnBlock": true},
            "steps": [{"details": {"LeaderActive": true}, "target": [{"CombinedPowerXOrLess": 4000}], "effect": {"WinTheGame": true}}]
        });
        let (action, unsupported) = convert(&raw);
        assert_eq!(action.desc, "SEARCHER");
        assert_eq!(action.steps.len(), 1);
        assert_eq!(action.steps[0].targets.len(), 1);
        assert_eq!(unsupported, settings_of(&raw));
    }

    /// Wave 7: the twenty-two settings are typed, each into its own field, and nothing is left over.
    #[test]
    fn wave7_settings_are_typed() {
        let raw = json!({
            "proc": {"OnRest": true, "SelfRestedCharacters": 2, "CostZeroOrXOrMoreExists": 8, "CostZeroExists": true,
                "DonXLessThanOpp": 2, "DonXOrLess": 6, "PowerXOrMore": 7000, "HandXOrMore": 5,
                "PreAllyOriginalPowerOrLower": 7000},
            "steps": [{
                "details": {"SelfRestedCharacters": 3, "OppPowerXOrMore": 7000, "CanUseOnPlays": true,
                    "FacedownLife": 1, "AllyCostOrMore": 8},
                "target": [{"OverrideUITargetCount": 2, "OnlyStrikeTypes": [3, 4], "PowerZero": true}],
                "effect": {"LoseBlocker": true, "OptionalReturnDon": true, "BuffPowerToOwnersEnd": -2000,
                    "TrashOppLife": 1, "Unblockable": true}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let p = &action.proc;
        assert!(p.on_rest && p.cost_zero_exists);
        assert_eq!(
            (p.self_rested_characters, p.cost_zero_or_x_or_more_exists, p.don_x_less_than_opp, p.don_x_or_less, p.power_x_or_more, p.hand_x_or_more, p.pre_ally_original_power_or_lower),
            (2, 8, 2, 6, 7000, 5, 7000)
        );
        let step = &action.steps[0];
        let d = &step.details;
        assert_eq!((d.self_rested_characters, d.opp_power_x_or_more, d.facedown_life, d.ally_cost_or_more), (3, 7000, 1, 8));
        assert!(d.can_use_on_plays);
        let t = &step.targets[0];
        assert_eq!((t.override_ui_target_count, t.only_strike_types.clone(), t.power_zero), (2, vec![3, 4], true));
        let e = &step.effect;
        assert!(e.lose_blocker && e.optional_return_don && e.unblockable);
        assert_eq!((e.buff_power_to_owners_end, e.trash_opp_life), (-2000, 1));
    }

    /// The seventeen settings of wave 8a, each with a non-default value: nothing is left over. Of
    /// `targetOverrides` only the five fields ST32-001 has are typed; another stays unsupported (check 1.2).
    /// A `TargetCount` of 999 ("any number", ST16-002) is read whole.
    #[test]
    fn wave8a_settings_are_typed() {
        let raw = json!({
            "proc": {"LeaderColorCountOrMore": 2, "LeaderStrikeTypeRequired": [1], "YourCharacterMatchingTargetKOd": true,
                "QueuedEndOfTurn": true, "PreTakeDamage": true},
            "steps": [{
                "details": {"LessThanXAvailableDon": 5},
                "target": [{"TargetCount": 999, "OverrideUITargetCount": 999, "NotBlocker": true}],
                "targetOverrides": [{"TargetCount": 1, "Leader": true, "FriendlyOnly": true, "ActiveOnly": true, "OnlyStrikeTypes": [1]}],
                "effect": {"BuffCombatXPerPrevTargets": 2000, "AddToLifeIsHidden": true, "DealDamage": true,
                    "QueueUpEndOfTurnAction": 2, "EndCombat": true}
            }]
        });
        let (action, unsupported) = convert(&raw);
        assert!(unsupported.is_empty(), "{unsupported:?}");
        let p = &action.proc;
        assert!(p.your_character_matching_target_k_od && p.queued_end_of_turn && p.pre_take_damage && p.is_replacement());
        assert_eq!((p.leader_color_count_or_more, p.leader_strike_type_required.clone()), (2, vec![1]));
        let step = &action.steps[0];
        assert_eq!(step.details.less_than_x_available_don, 5);
        assert_eq!((step.targets[0].target_count, step.targets[0].override_ui_target_count), (999, 999));
        assert!(step.targets[0].not_blocker);
        let o = &step.target_overrides[0];
        assert!(o.leader && o.friendly_only && o.active_only && o.target_count == 1 && o.only_strike_types == [1]);
        let e = &step.effect;
        assert!(e.add_to_life_is_hidden && e.deal_damage && e.end_combat);
        assert_eq!((e.buff_combat_x_per_prev_targets, e.queue_up_end_of_turn_action), (2000, 2));

        let other = json!({"proc": {}, "steps": [{"targetOverrides": [{"DeployedCharacter": true}], "effect": {}}]});
        let (_, unsupported) = convert(&other);
        assert_eq!(unsupported.into_iter().collect::<Vec<_>>(), ["targetOverrides.DeployedCharacter"]);
    }
}
