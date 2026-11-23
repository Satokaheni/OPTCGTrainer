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

    /// Whether `uid` may be chosen in the current slot.
    pub(crate) fn viable(&self, step: &v3::Step, a: &ActiveEffect, uid: Uid) -> bool {
        if self.needs_deploy_swap(step, a) && a.picked[a.slot].len() == 1 {
            return self.in_zone(uid, ZoneKind::Characters) && self.card(uid).owner == a.seat;
        }
        let Some(t) = Self::slot_target(step, a) else {
            return false;
        };
        let c = self.card(uid);
        let def = self.db.def(c.card);
        let cost = i32::from(self.cost(uid));
        // Sim 4121: an effect can't play a Character while its owner is locked out of playing them.
        if step.effect.deploy_character && self.play_is_locked(uid) {
            return false;
        }
        let picked = &a.picked[a.slot];
        if picked.contains(&uid) {
            return false;
        }
        // The sim compares the uid's sign with the resolving seat; our uids are signed the same way.
        if t.friendly_only && c.owner != a.seat || t.enemy_only && c.owner == a.seat {
            return false;
        }
        if t.cost_or_less > 0 && cost > i32::from(t.cost_or_less) {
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
        if !t.only_categories.is_empty() && !self.has_any_category(uid, &t.only_categories) {
            return false;
        }
        if t.combined_cost_x_or_less > 0 {
            let counted = if t.second_cost_or_less_check_prev_target {
                &a.prev
            } else {
                picked
            };
            let sum: i32 = counted.iter().map(|&o| i32::from(self.cost(o))).sum();
            if sum + cost > i32::from(t.combined_cost_x_or_less) {
                return false;
            }
        }
        if t.original_cost_or_less > 0 && i32::from(def.cost) > i32::from(t.original_cost_or_less) {
            return false;
        }
        if t.cost_zero && cost > 0 {
            return false;
        }
        if t.cost_or_more > 0 && cost < i32::from(t.cost_or_more) {
            return false;
        }
        self.valid_location(t, a, uid)
    }

    fn valid_location(&self, t: &v3::Target, a: &ActiveEffect, uid: Uid) -> bool {
        t.deployed_character && self.in_zone(uid, ZoneKind::Characters)
            || t.hand_card && self.in_zone(uid, ZoneKind::Hand)
            || t.top_deck_card && a.shown.contains(&uid)
            || t.leader && self.in_zone(uid, ZoneKind::Leader)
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
            return 0;
        };
        if t.auto_self || t.auto_all_matching_targets {
            return 0;
        }
        let mut n = usize::from(t.target_count);
        if self.needs_deploy_swap(step, a) {
            let first = a.picked[a.slot][0];
            if self.db.def(self.card(first).card).kind != CardKind::Character {
                n -= 1;
            }
            n += 1;
        }
        if a.forced
            && !self.needs_deploy_swap(step, a)
            && !self.any_viable(step, a)
            && Self::cant_cancel(step, a)
        {
            return 0;
        }
        n.saturating_sub(a.picked[a.slot].len())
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
        let add: Vec<Uid> = if t.auto_self {
            if a.picked[a.slot].is_empty() {
                vec![a.source]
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
        })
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

    /// Sim `TempCheckCardIsViableTargetV3` 16340: viability against a fresh copy of the effect,
    /// with nothing chosen yet.
    pub(crate) fn viable_fresh(&self, a: &ActiveEffect, uid: Uid) -> bool {
        let step = self.step_of(a);
        if step.targets.is_empty() {
            return true;
        }
        let probe = ActiveEffect {
            slot: 0,
            picked: vec![Vec::new(); step.targets.len()],
            prev: Vec::new(),
            prev_names: Vec::new(),
            shown: Vec::new(),
            ..a.clone()
        };
        self.viable(&step, &probe, uid)
    }
}
