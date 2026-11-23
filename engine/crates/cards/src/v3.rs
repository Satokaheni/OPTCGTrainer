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
    /// Empty: no condition. Otherwise the owner's Leader must have one of these names.
    pub leader_name_required: Vec<String>,
    /// Empty: no condition. Otherwise the owner's Leader must have one of these types.
    pub leader_category_required: Vec<u16>,
    /// The card must be active.
    pub active: bool,
    /// The card must be rested.
    pub rested: bool,
    /// On a passive: the owner needs Characters of this printed cost or more, at least
    /// `ally_cost_count` of them (at least 1 when that is 0).
    pub ally_base_cost_or_more: u8,
    pub ally_cost_count: u8,
    /// The owner has at least one Character and none has a printed Counter.
    pub field_is_only_counterless: bool,
    /// An effect trashed a card from the owner's hand this turn.
    pub my_hand_trashed: bool,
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
    /// The same, for any of the owner's Characters (this one included).
    pub pre_ally_trash: bool,
    pub pre_ally_bounce: bool,
    pub pre_ally_deck_bottom: bool,
    pub pre_ally_send_to_top_life: bool,
    pub pre_ally_send_to_bottom_life: bool,
    pub pre_ally_ko_effect_only: bool,
    /// Empty: any Character. Otherwise the ally replacements cover only Characters of these types.
    pub pre_ally_category: Vec<u16>,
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
    /// Active DON!! in the resolving player's cost area.
    pub available_don: u8,
    /// The step runs unless the resolving player has 5 Characters all of this cost or more.
    pub board_less_than_cost_x: u8,
    /// At least this many cards in the effect's look list (the sim's `lgo_TopDeck`).
    pub top_deck_count_or_more: u8,
    /// A card of one of these types is in the look list.
    pub top_deck_has_category: Vec<u16>,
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
    /// How many cards to choose ("up to" unless the step is `required`).
    pub target_count: u8,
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
    /// Current cost.
    pub cost_or_less: u8,
    pub cost_or_more: u8,
    /// Current cost 0 or less.
    pub cost_zero: bool,
    /// Printed cost.
    pub original_cost_or_less: u8,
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
}

/// One button of a choice step: pressing it continues the effect at `jump_to_step`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub button_text: String,
    pub jump_to_step: u8,
}

/// What a step does. The sim runs these in a fixed order, not the card's text order. Every number
/// is "nothing" at 0 and every flag when false.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effect {
    /// The keyword effect [Blocker] (CR 10-1-4), when on a passive action.
    pub blocker: bool,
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
    /// The resolving player can't play Character cards for the rest of the turn.
    pub cant_play_any_characters_to_field: bool,
    /// Trash the effect's own card from the field or hand.
    pub trash_self: bool,
    /// Rest the effect's own card (a cost).
    pub rest_self: bool,
    /// Play the chosen card (from hand or the look list) as a Character or Stage.
    pub deploy_character: bool,
    /// The chosen cards can't attack until the end of their owner's next turn's End Phase.
    pub cant_attack: bool,
    /// Power added to the chosen cards for the rest of the turn.
    pub buff_power: i32,
    /// Power added to the chosen cards for the rest of the battle.
    pub buff_combat_power: i32,
    /// The chosen cards gain [Unblockable] for the rest of the turn.
    pub gain_unblockable: bool,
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
            leader_name_required: s.take("LeaderNameRequired"),
            leader_category_required: s.take("LeaderCategoryRequired"),
            active: s.take("Active"),
            rested: s.take("Rested"),
            ally_base_cost_or_more: s.take("AllyBaseCostOrMore"),
            ally_cost_count: s.take("AllyCostCount"),
            field_is_only_counterless: s.take("FieldIsOnlyCounterless"),
            my_hand_trashed: s.take("MyHandTrashed"),
            only_opp_actions: s.take("OnlyOppActions"),
            pre_trash: s.take("PreTrash"),
            pre_bounce: s.take("PreBounce"),
            pre_deck_bottom: s.take("PreDeckBottom"),
            pre_send_to_top_life: s.take("PreSendToTopLife"),
            pre_send_to_bottom_life: s.take("PreSendToBottomLife"),
            pre_ko_effect_only: s.take("PreKOEffectOnly"),
            pre_ally_trash: s.take("PreAllyTrash"),
            pre_ally_bounce: s.take("PreAllyBounce"),
            pre_ally_deck_bottom: s.take("PreAllyDeckBottom"),
            pre_ally_send_to_top_life: s.take("PreAllySendToTopLife"),
            pre_ally_send_to_bottom_life: s.take("PreAllySendToBottomLife"),
            pre_ally_ko_effect_only: s.take("PreAllyKOEffectOnly"),
            pre_ally_category: s.take("PreAllyCategory"),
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
            || self.pre_ally_trash
            || self.pre_ally_bounce
            || self.pre_ally_deck_bottom
            || self.pre_ally_send_to_top_life
            || self.pre_ally_send_to_bottom_life
            || self.pre_ally_ko_effect_only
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
            available_don: s.take("AvailableDon"),
            board_less_than_cost_x: s.take("BoardLessThanCostX"),
            top_deck_count_or_more: s.take("TopDeckCountOrMore"),
            top_deck_has_category: s.take("TopDeckHasCategory"),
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
            cost_or_less: s.take("CostOrLess"),
            cost_or_more: s.take("CostOrMore"),
            cost_zero: s.take("CostZero"),
            original_cost_or_less: s.take("OriginalCostOrLess"),
            combined_cost_x_or_less: s.take("CombinedCostXOrLess"),
            only_categories: s.take("OnlyCategories"),
            only_colors: s.take("OnlyColors"),
            only_names: s.take("OnlyNames"),
            not_names: s.take("NotNames"),
            only_types: s.take("OnlyTypes"),
            no_duplicate_names: s.take("NoDuplicateNames"),
            second_cost_or_less_check_prev_target: s.take("SecondCostOrLessCheckPrevTarget"),
        }
    }
}

impl Effect {
    fn from_raw(s: &mut Section) -> Self {
        let choices = s.children("Choices", |c| Choice {
            button_text: c.take("ButtonText"),
            jump_to_step: c.take("JumpToStep"),
        });
        // The list itself is a setting too; each choice's fields were taken just above.
        let _: Vec<Value> = s.take("Choices");
        Effect {
            blocker: s.take("Blocker"),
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
            cant_play_any_characters_to_field: s.take("CantPlayAnyCharactersToField"),
            trash_self: s.take("TrashSelf"),
            rest_self: s.take("RestSelf"),
            deploy_character: s.take("DeployCharacter"),
            cant_attack: s.take("CantAttack"),
            buff_power: s.take("BuffPower"),
            buff_combat_power: s.take("BuffCombatPower"),
            gain_unblockable: s.take("GainUnblockable"),
            silence: s.take("Silence"),
            trash_card: s.take("TrashCard"),
            send_to_hand: s.take("SendToHand"),
            send_to_deck_bottom: s.take("SendToDeckBottom"),
            force_opponent: s.take("ForceOpponent"),
            top_deck_to_deck_bottom: s.take("TopDeckToDeckBottom"),
            top_deck_to_deck_top: s.take("TopDeckToDeckTop"),
            field_cant_attack: s.take("FieldCantAttack"),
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
        let effect = Effect::from_raw(&mut Section::new("effect", step.get("effect").unwrap_or(&null), &mut consumed));
        steps.push(Step { details, targets, effect });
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
        assert_eq!(step.effect.choices, [Choice { button_text: "a".into(), jump_to_step: 3 }]);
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
            "steps": [{"details": {}, "target": [], "effect": {"KOCard": true}}]
        });
        let (_, unsupported) = convert(&ko);
        assert_eq!(unsupported, BTreeSet::from(["effect.KOCard".to_owned()]));
    }

    #[test]
    fn convert_reports_every_untyped_setting() {
        let raw = json!({
            "InternalDesc": "SEARCHER",
            "proc": {"OnBlock": true},
            "steps": [{"details": {"LeaderActive": true}, "target": [{"PowerXOrLess": 3000}], "effect": {"KOCard": true}}]
        });
        let (action, unsupported) = convert(&raw);
        assert_eq!(action.desc, "SEARCHER");
        assert_eq!(action.steps.len(), 1);
        assert_eq!(action.steps[0].targets.len(), 1);
        assert_eq!(unsupported, settings_of(&raw));
    }
}
