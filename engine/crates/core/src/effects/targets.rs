//! Which cards a step may choose (sim `CheckCardIsViableTargetV3` 4086, `ValidV3TargetLocation`
//! 16260) and how many remain to choose (`RemainingTargetsToSelect` 30644).

use optcg_cards::{CardKind, v3};

use super::ActiveEffect;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

const FIELD_CHARACTERS: usize = 5;

fn kind_index(k: CardKind) -> u8 {
    match k {
        CardKind::Leader => 0,
        CardKind::Character => 1,
        CardKind::Event => 2,
        CardKind::Stage => 3,
    }
}

impl Game {
    pub(crate) fn step_of(&self, a: &ActiveEffect) -> v3::Step {
        self.action_of(a.source, a.action).steps[a.step].clone()
    }

    /// The step's target in its current slot, if it has one.
    fn slot_target<'a>(step: &'a v3::Step, a: &ActiveEffect) -> Option<&'a v3::Target> {
        step.targets.get(a.slot)
    }

    pub(crate) fn in_zone(&self, uid: Uid, z: ZoneKind) -> bool {
        self.zone_uids(self.card(uid).owner, z).contains(&uid)
    }

    /// A Leader, Character or Stage: what a card effect rests, sets active or freezes.
    pub(crate) fn on_board(&self, uid: Uid) -> bool {
        self.on_field(uid) || self.in_zone(uid, ZoneKind::Stage)
    }

    pub(crate) fn on_field(&self, uid: Uid) -> bool {
        self.in_zone(uid, ZoneKind::Leader) || self.in_zone(uid, ZoneKind::Characters)
    }

    /// Sim `CardHasName` 12950: the printed name, or an extra name while not negated.
    pub(crate) fn has_name(&self, uid: Uid, name: &str) -> bool {
        let c = self.card(uid);
        let def = self.db.def(c.card);
        def.name == name || (!c.silenced && def.extra_names.iter().any(|n| n == name))
    }

    pub(crate) fn has_any_name(&self, uid: Uid, names: &[String]) -> bool {
        names.iter().any(|n| self.has_name(uid, n))
    }

    pub(crate) fn has_any_category(&self, uid: Uid, categories: &[u16]) -> bool {
        let def = self.db.def(self.card(uid).card);
        categories.iter().any(|c| def.categories.contains(c))
    }

    /// Sim `CharacterNameIsInDeploy` 12378, without the Leader: another Character or Stage of
    /// `checker`'s owner has `name`. A Character at negative power has it too (CR 1-3-6-1), where
    /// the sim stops counting it unless `checker` shares the name (13459; D053).
    pub(crate) fn other_ally_named(&self, checker: Uid, name: &str) -> bool {
        let owner = self.card(checker).owner;
        if self.sim_names {
            let same_name = self.has_name(checker, name);
            let character = self.zone_uids(owner, ZoneKind::Characters).iter().any(|&uid| {
                uid != checker && self.has_name(uid, name) && (same_name || self.base_power(uid) >= 0 && self.power(uid) >= 0)
            });
            return character
                || self.zone_uids(owner, ZoneKind::Stage).iter().any(|&uid| uid != checker && self.has_name(uid, name));
        }
        [ZoneKind::Characters, ZoneKind::Stage]
            .into_iter()
            .any(|zone| self.zone_uids(owner, zone).iter().any(|&uid| uid != checker && self.has_name(uid, name)))
    }

    fn named_like(&self, uid: Uid, other: Uid) -> bool {
        let name = &self.db.def(self.card(other).card).name;
        self.has_name(uid, name)
    }

    /// Sim `ActionV3StepNeedsToDeploySwap` 30619: playing a Character into a full field, after it
    /// was chosen, also chooses one of the player's Characters to trash.
    pub(crate) fn needs_deploy_swap(&self, step: &v3::Step, a: &ActiveEffect) -> bool {
        step.effect.deploy_character
            && self.zone_uids(a.seat, ZoneKind::Characters).len() >= FIELD_CHARACTERS
            && !a.picked[a.slot].is_empty()
    }

    /// Sim `ActionV3StepNeedsToSelfDeploySwap` 31914: a Character that plays itself into a full
    /// field also chooses one of its player's Characters to trash. The sim asks it even when the
    /// card is on the field, and then plays nothing; here it is asked only when there is a card to
    /// play: in its owner's hand or trash, or in no area as a resolving [Trigger] is.
    pub(crate) fn needs_self_deploy_swap(&self, step: &v3::Step, a: &ActiveEffect) -> bool {
        step.effect.deploy_self
            && self.zone_uids(a.seat, ZoneKind::Characters).len() >= FIELD_CHARACTERS
            && self.kind_of(a.source) == CardKind::Character
            && self.self_deployable(a.source)
    }

    /// Where a card that plays itself may be: in its owner's hand or trash, or in no area.
    pub(crate) fn self_deployable(&self, uid: Uid) -> bool {
        matches!(self.zone_of_opt(uid), None | Some(ZoneKind::Hand | ZoneKind::Trash))
    }

    /// Whether `uid` may be chosen in the current slot.
    pub(crate) fn viable(&self, step: &v3::Step, a: &ActiveEffect, uid: Uid) -> bool {
        if self.needs_self_deploy_swap(step, a) {
            return self.in_zone(uid, ZoneKind::Characters) && self.card(uid).owner == a.seat;
        }
        if self.needs_deploy_swap(step, a) && a.picked[a.slot].len() == 1 {
            return self.in_zone(uid, ZoneKind::Characters) && self.card(uid).owner == a.seat;
        }
        let Some(t) = Self::slot_target(step, a) else {
            return false;
        };
        step.target_overrides.iter().any(|o| self.viable_as(step, a, o, uid)) || self.viable_as(step, a, t, uid)
    }

    /// Whether `uid` passes `t` in the current slot, `t` being the slot's target or one of the step's
    /// overrides, each read as a whole target (sim `CheckCardIsViableTargetV3` with `iOverride`).
    fn viable_as(&self, step: &v3::Step, a: &ActiveEffect, t: &v3::Target, uid: Uid) -> bool {
        let c = self.card(uid);
        let def = self.db.def(c.card);
        // Asked only where a test needs it: a passive's target is tried while the cost it
        // changes is being worked out (`Game::cost`), so reading it first would never end.
        let cost = || i32::from(self.cost(uid));
        // Sim 4121: an effect can't play a Character while its owner is locked out of playing them.
        if step.effect.deploy_character && self.play_is_locked(uid) {
            return false;
        }
        // Sim 4421: nor is a Character that no effect may K.O., or no opponent's effect may remove.
        if step.effect.ko_card && self.ko_refused_at_choice(a, uid) {
            return false;
        }
        // Sim 4425: a Character that an opponent's effect can't remove isn't offered to one that
        // would, unless the step is the other player's own (`bOpponentReaction`).
        if Self::removes_from_field(step) && !a.forced && self.removal_refused(a, uid) {
            return false;
        }
        let picked = &a.picked[a.slot];
        if picked.contains(&uid) {
            return false;
        }
        // Sim 4256: not the card whose effect it is, however the effect came to be.
        if t.not_self && uid == a.source {
            return false;
        }
        // The sim compares the uid's sign with the resolving seat; our uids are signed the same way.
        if t.friendly_only && c.owner != a.seat || t.enemy_only && c.owner == a.seat {
            return false;
        }
        // Sim 4286: only what the previous step chose first. The flag is dead on a card that picks
        // itself (`auto_self` adds it before any check, sim 31959).
        if t.require_previous_targets && !a.prev.contains(&uid) {
            return false;
        }
        if t.cost_or_less > 0 && cost() > i32::from(t.cost_or_less) {
            return false;
        }
        // Sim 4366, before the names below and `NameOverrides`.
        if t.cost_don_or_less && cost() > i32::from(self.don_on_field(a.seat)) {
            return false;
        }
        if !t.not_names.is_empty() && self.has_any_name(uid, &t.not_names) {
            return false;
        }
        if t.no_duplicate_names
            && picked
                .iter()
                .chain(&a.prev)
                .chain(&a.prev_names)
                .any(|&o| self.named_like(uid, o))
        {
            return false;
        }
        // Sim 4370: a card with one of these names is only asked where it lies; every check below
        // is skipped for it (the type, colour, category, power, state and [Trigger] ones).
        if self.name_overrides(t, uid) {
            return self.valid_location(t, a, uid);
        }
        if !t.only_names.is_empty() && !self.has_any_name(uid, &t.only_names) {
            return false;
        }
        if !t.only_types.is_empty() && !t.only_types.contains(&kind_index(def.kind)) {
            return false;
        }
        if !t.only_colors.is_empty()
            && !def
                .colors
                .iter()
                .any(|&col| t.only_colors.contains(&(col as u8)))
        {
            return false;
        }
        if !t.only_categories.is_empty()
            && !(t.by_text_categories_leader_only && def.kind != CardKind::Leader)
            && !self.has_any_category(uid, &t.only_categories)
        {
            return false;
        }
        // Sim 4405, `CardMatchesStrikeTypes` 14283: any attribute of the card is one of these.
        if !t.only_strike_types.is_empty() && !def.attributes.iter().any(|a| t.only_strike_types.contains(a)) {
            return false;
        }
        if t.combined_cost_x_or_less > 0 {
            let counted = if t.second_cost_or_less_check_prev_target {
                &a.prev
            } else {
                picked
            };
            let sum: i32 = counted.iter().map(|&o| i32::from(self.cost(o))).sum();
            if sum + cost() > i32::from(t.combined_cost_x_or_less) {
                return false;
            }
        }
        if t.original_cost_or_less > 0 && i32::from(def.cost) > i32::from(t.original_cost_or_less) {
            return false;
        }
        if t.original_cost_or_more > 0 && i32::from(def.cost) < i32::from(t.original_cost_or_more) {
            return false;
        }
        if t.cost_zero && cost() > 0 {
            return false;
        }
        if t.cost_or_more > 0 && cost() < i32::from(t.cost_or_more) {
            return false;
        }
        // Sim 4409: the power now, which counts given DON!! in the owner's turn only.
        if t.power_x_or_less > 0 && self.power(uid) > t.power_x_or_less {
            return false;
        }
        // Sim 4462: the printed power and what moved the base, none of the DON!! or other effects.
        if t.original_power_x_or_less > 0 && self.base_power(uid) > t.original_power_x_or_less {
            return false;
        }
        // Sim 4494: the same reading, from below. With the `OrLess` of the same number it is exactly that.
        if t.original_power_x_or_more > 0 && self.base_power(uid) < t.original_power_x_or_more {
            return false;
        }
        // Sim 4498: the power now, a negative one staying negative (CR 1-3-6-1).
        if t.power_x_or_more > 0 && self.power(uid) < t.power_x_or_more {
            return false;
        }
        // Sim 4413: 0 power or less, a negative power included.
        if t.power_zero && self.power(uid) > 0 {
            return false;
        }
        // Ours, the words of OP06-103: exactly 0.
        if t.by_text_power_is_zero && self.power(uid) != 0 {
            return false;
        }
        // Sim 4585, `CardHasBlocker` 13682: a card that lost [Blocker] has none whatever else it has.
        if t.has_blocker && !crate::keywords::has_blocker(self, uid) {
            return false;
        }
        // Sim 4589, the same reading turned round.
        if t.not_blocker && crate::keywords::has_blocker(self, uid) {
            return false;
        }
        // Sim 4546, 4550.
        if t.active_only && c.rested || t.rested_only && !c.rested {
            return false;
        }
        // Sim 4551: a card that can't be rested isn't offered to an effect that rests, a price
        // included. DON!! are picked by kind and aren't affected.
        if step.effect.rest && self.cant_rest(uid) {
            return false;
        }
        // Sim 4581, `CardHasATrigger` 16793: a negated card has none.
        if t.has_trigger && (c.silenced || !crate::keywords::has_trigger(self, uid)) {
            return false;
        }
        self.valid_location(t, a, uid)
    }

    /// Sim `CardHasNames` 32940 for a target's `NameOverrides`.
    fn name_overrides(&self, t: &v3::Target, uid: Uid) -> bool {
        !t.name_overrides.is_empty() && self.has_any_name(uid, &t.name_overrides)
    }

    fn valid_location(&self, t: &v3::Target, a: &ActiveEffect, uid: Uid) -> bool {
        t.deployed_character && self.in_zone(uid, ZoneKind::Characters)
            || t.hand_card && self.in_zone(uid, ZoneKind::Hand)
            || t.top_deck_card && a.shown.contains(&uid)
            || t.leader && self.in_zone(uid, ZoneKind::Leader)
            || t.stage_card && self.in_zone(uid, ZoneKind::Stage)
            || t.trash_card && self.in_zone(uid, ZoneKind::Trash)
    }

    /// The cards a player could click, in the bridge's order (`TargetCandidates`): each seat's
    /// Leader, Characters, Stage and hand, then the look list. The trash is not clickable; trash
    /// cards are chosen through the look list.
    fn candidates(&self, a: &ActiveEffect) -> Vec<Uid> {
        let mut out: Vec<Uid> = Seat::BOTH
            .into_iter()
            .flat_map(|s| {
                [
                    ZoneKind::Leader,
                    ZoneKind::Characters,
                    ZoneKind::Stage,
                    ZoneKind::Hand,
                ]
                .into_iter()
                .flat_map(move |z| self.zone_uids(s, z).iter().copied())
            })
            .collect();
        for &uid in &a.shown {
            if !out.contains(&uid) {
                out.push(uid);
            }
        }
        out
    }

    pub(crate) fn viable_targets(&self, step: &v3::Step, a: &ActiveEffect) -> Vec<Uid> {
        self.candidates(a)
            .into_iter()
            .filter(|&uid| self.viable(step, a, uid))
            .collect()
    }

    /// Sim `RemainingTargetsToSelect`. A target with `target_count` 0 and no `auto_*` flag asks
    /// for nothing (see [`v3::Target`]).
    pub(crate) fn remaining(&self, step: &v3::Step, a: &ActiveEffect) -> usize {
        let Some(t) = Self::slot_target(step, a) else {
            // Sim 32034: the Character to trash for a card that plays itself, from the list the
            // step has for it instead of a target.
            return if self.needs_self_deploy_swap(step, a) {
                1usize.saturating_sub(a.picked[a.slot].len())
            } else {
                0
            };
        };
        if t.auto_self || t.auto_all_matching_targets {
            return 0;
        }
        // Sim 30690: the copy is never asked for, except that a card played into a full field
        // also needs the Character to trash.
        if t.auto_copy_previous_targets {
            return if self.needs_deploy_swap(step, a) {
                2usize.saturating_sub(a.picked[a.slot].len())
            } else {
                0
            };
        }
        let mut n = usize::from(t.target_count);
        if step.effect.don_minus > 0 {
            n = usize::from(step.effect.don_minus);
            // Sim 31944: the other player's price, with no way to say no, takes what they have.
            if a.forced && step.details.no_cancel && step.details.full_targets_required.contains(&(a.slot as u8)) {
                n = n.min(self.don_pool(t, a.seat) + Self::picked_n(a));
            }
        }
        if self.needs_deploy_swap(step, a) {
            let first = a.picked[a.slot][0];
            if self.db.def(self.card(first).card).kind != CardKind::Character {
                n -= 1;
            }
            n += 1;
        }
        // Sim 32024: cards that take a rested DON!! each can't outnumber the rested DON!! to give.
        if step.effect.attach_rested_don && step.targets.first().is_some_and(|t| t.friendly_only) {
            n = n.min(usize::from(self.don(a.seat).rested));
        }
        if a.forced
            && !self.needs_deploy_swap(step, a)
            && !self.any_viable(step, a)
            && self.cant_cancel(step, a)
        {
            return 0;
        }
        n.saturating_sub(Self::picked_n(a))
    }

    /// The targets that `remaining` fills by itself: the effect's own card, or every match.
    pub(crate) fn fill_auto_targets(&mut self) {
        let Some(a) = self.effects.active.as_ref() else {
            return;
        };
        let step = self.step_of(a);
        let Some(t) = Self::slot_target(&step, a) else {
            return;
        };
        // The sim adds the card in `RemainingTargetsToSelect` (31959), which a step whose
        // condition fails never reaches.
        if !self.can_use_step(a) {
            return;
        }
        let add: Vec<Uid> = if t.auto_self {
            // Sim 30676: an effect that K.O.s its own card doesn't take one nothing may K.O.
            let refused = step.effect.ko_card && self.immune_to_noncombat_ko(a.source, self.card(a.source).owner);
            if a.picked[a.slot].is_empty() && !refused {
                vec![a.source]
            } else {
                Vec::new()
            }
        } else if t.auto_copy_previous_targets {
            if a.picked[a.slot].is_empty() {
                a.prev.clone()
            } else {
                Vec::new()
            }
        } else if t.auto_all_matching_targets {
            self.all_matching(&step, a)
        } else {
            Vec::new()
        };
        if let Some(a) = self.effects.active.as_mut() {
            let slot = a.slot;
            a.picked[slot].extend(add);
        }
    }

    /// The cards `RemainingValidV3Targets` walks, in its order: Characters, hands, the look list,
    /// Leaders, then trashes, each for both seats.
    fn scan_order(&self, t: &v3::Target, a: &ActiveEffect) -> Vec<Uid> {
        let both = |z: ZoneKind| -> Vec<Uid> {
            Seat::BOTH
                .into_iter()
                .flat_map(|s| self.zone_uids(s, z).to_vec())
                .collect()
        };
        let mut order = Vec::new();
        if t.deployed_character {
            order.extend(both(ZoneKind::Characters));
        }
        if t.hand_card {
            order.extend(both(ZoneKind::Hand));
        }
        if t.top_deck_card {
            order.extend(a.shown.iter().copied());
        }
        if t.leader {
            order.extend(both(ZoneKind::Leader));
        }
        if t.stage_card {
            order.extend(both(ZoneKind::Stage));
        }
        if t.trash_card {
            order.extend(both(ZoneKind::Trash));
        }
        order
    }

    /// Sim `RemainingValidV3Targets`: whether anything can still be chosen in this slot.
    pub(crate) fn any_viable(&self, step: &v3::Step, a: &ActiveEffect) -> bool {
        Self::slot_target(step, a).is_some_and(|t| {
            self.scan_order(t, a)
                .into_iter()
                .any(|uid| self.viable(step, a, uid))
        }) || !self.viable_dons(step, a).is_empty()
    }

    /// Sim `RemainingValidV3Targets` with `bAddEveryFound`: every card viable given those added
    /// before it.
    fn all_matching(&self, step: &v3::Step, a: &ActiveEffect) -> Vec<Uid> {
        let Some(t) = Self::slot_target(step, a) else {
            return Vec::new();
        };
        let mut probe = a.clone();
        let slot = probe.slot;
        for uid in self.scan_order(t, a) {
            if self.viable(step, &probe, uid) {
                probe.picked[slot].push(uid);
            }
        }
        probe.picked[slot].split_off(a.picked[slot].len())
    }

    /// Sim `TempCheckCardIsViableTargetV3` 17437: viability against a fresh copy of the effect
    /// for its card's owner (`iPlayerID`), with nothing chosen yet and no step handed to the other
    /// player: "EnemyOnly" means the owner's opponent even where that opponent now resolves it.
    pub(crate) fn viable_fresh(&self, a: &ActiveEffect, uid: Uid) -> bool {
        let step = self.step_of(a);
        if step.targets.is_empty() {
            return true;
        }
        let probe = ActiveEffect {
            seat: self.card(a.source).owner,
            forced: false,
            slot: 0,
            picked: vec![Vec::new(); step.targets.len()],
            dons: vec![Vec::new(); step.targets.len()],
            prev: Vec::new(),
            prev_dons: 0,
            prev_names: Vec::new(),
            shown: Vec::new(),
            ..a.clone()
        };
        self.viable(&step, &probe, uid)
    }
}

#[cfg(test)]
mod tests {
    use optcg_cards::testing::set_db;

    use crate::ids::{Seat, ZoneKind};
    use crate::testing::{Scenario, uid};

    /// D053, read by `NameInYourDeploy` and by `AllyNameNotInPlay` through the same function: a
    /// Character at negative power is a Character with its name (CR 1-3-6-1), and another card's
    /// check finds it. The card itself doesn't count, and a Stage does.
    #[test]
    fn a_character_at_negative_power_still_has_its_name() {
        let deck = ["OP02-060"; 8];
        let mut g = Scenario::new(set_db("1.46b"), ["OP17-039", "OP09-042"])
            .deck(Seat::P0, &deck)
            .deck(Seat::P1, &deck)
            .field(Seat::P0, &["OP10-008", "OP10-017"])
            .build();
        let (scotch, rock) = (uid(&g, Seat::P0, ZoneKind::Characters, "OP10-008"), uid(&g, Seat::P0, ZoneKind::Characters, "OP10-017"));
        assert!(g.other_ally_named(scotch, "Rock"), "at its printed power");
        g.card_mut(rock).base_power_change = -10_000;
        assert!(g.power(rock) < 0, "{}", g.power(rock));
        assert!(g.other_ally_named(scotch, "Rock"), "below 0 it is still a [Rock]");
        assert!(!g.other_ally_named(rock, "Rock"), "never the card itself");
        assert!(!g.other_ally_named(scotch, "Scotch"), "and not a name no other card has");
        g.set_sim_names(true);
        assert!(!g.other_ally_named(scotch, "Rock"), "the sim's reading (D053, the replay's copy) skips it");
        assert!(!g.other_ally_named(rock, "Rock"));
    }

    /// `data/card_text_1.46b.jsonl`, EB05-010 Nico Robin: "When one of your Characters with the <Wisdom>
    /// attribute and without [Blocker] is K.O.'d". The first step's target is that filter (`NotBlocker`,
    /// sim 4589, `CardHasBlocker`): EB01-057 Shirahoshi has [Blocker] and fails it, EB05-055 Nami has none
    /// and passes.
    #[test]
    fn eb05_010_filter_refuses_a_character_with_blocker() {
        let deck = ["OP02-060"; 8];
        let g = Scenario::new(set_db("1.46b"), ["EB05-010", "OP09-042"])
            .deck(Seat::P0, &deck)
            .deck(Seat::P1, &deck)
            .field(Seat::P0, &["EB01-057", "EB05-055"])
            .build();
        let robin = g.zone_uids(Seat::P0, ZoneKind::Leader)[0];
        let fresh = g.fresh_effect(robin, 0);
        let shirahoshi = uid(&g, Seat::P0, ZoneKind::Characters, "EB01-057");
        let nami = uid(&g, Seat::P0, ZoneKind::Characters, "EB05-055");
        assert!(g.viable_fresh(&fresh, nami), "a <Wisdom> Character without [Blocker]");
        assert!(!g.viable_fresh(&fresh, shirahoshi), "a <Wisdom> Character with [Blocker]");
    }
}
