//! Passive ("permanent") effects (CR 8-1-3-3) and the conditions an action needs: the sim's
//! `V3PassiveInEffect` 3108 and the part of `CanUseV3Action` 2633 it shares. Passives are read from
//! the table whenever a rule needs them and never stored, so one whose condition stops holding stops
//! applying at once.

use optcg_cards::v3;

use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

impl Game {
    /// The conditions both the passive check and `CanUseV3Action` read. Neither [Once Per Turn]
    /// nor the active DON!! to rest is among them: the passive check doesn't read those. The DON!!
    /// given to the card is (`DonX`), so a passive stops at once when they leave.
    pub(crate) fn conditions_hold(&self, source: Uid, action: &v3::Action) -> bool {
        let c = self.card(source);
        let p = &action.proc;
        let owner = c.owner;
        let leader = self.zone_uids(owner, ZoneKind::Leader)[0];
        let hand = self.zone_uids(owner, ZoneKind::Hand).len();
        !(c.silenced && !action.temp
            || p.your_turn && owner != self.turn_player
            || p.opponent_turn && owner == self.turn_player
            || p.active && c.rested
            || p.rested && !c.rested
            || p.don_x > 0 && c.don < p.don_x
            || p.hand_x_or_less > 0 && hand > usize::from(p.hand_x_or_less)
            || p.field_is_only_counterless && !self.only_counterless(owner)
            || p.my_hand_trashed && !self.history[owner.index()].hand_trashed
            || !p.leader_category_required.is_empty()
                && !self.has_any_category(leader, &p.leader_category_required)
            || !p.leader_name_required.is_empty()
                && !self.has_any_name(leader, &p.leader_name_required)
            || p.cost_x_or_more_exists > 0 && !self.any_character_costs(p.cost_x_or_more_exists)
            || p.trash_x_or_more > 0
                && self.zone_uids(owner, ZoneKind::Trash).len() < usize::from(p.trash_x_or_more)
            || p.life_x_or_more > 0
                && self.zone_uids(owner, ZoneKind::Life).len() < usize::from(p.life_x_or_more)
            || p.life_x_or_less > 0
                && self.zone_uids(owner, ZoneKind::Life).len() > usize::from(p.life_x_or_less)
            || p.facedown_life > 0 && self.top_facedown_life(owner) < usize::from(p.facedown_life)
            || p.self_attached_don > 0 && self.given_don(owner) < usize::from(p.self_attached_don)
            || !p.name_in_your_deploy.is_empty()
                && !p.name_in_your_deploy.iter().any(|name| self.other_ally_named(source, name))
            || p.ally_cost_or_more > 0 && !self.ally_character_costs(owner, p.ally_cost_or_more)
            || p.opp_char_base_x_or_more > 0
                && !self.opponent_has_base_power(owner, p.opp_char_base_x_or_more)
            || p.self_rested_characters > 0
                && self.rested_characters(owner) < usize::from(p.self_rested_characters)
            || p.cost_zero_or_x_or_more_exists > 0
                && !(self.any_character_cost_zero(Seat::BOTH)
                    || self.any_character_costs(p.cost_zero_or_x_or_more_exists))
            || p.cost_zero_exists && !self.any_character_cost_zero(Seat::BOTH)
            || p.by_text_opp_cost_zero_exists && !self.any_character_cost_zero([owner.other()])
            || p.by_text_opp_two_base_cost_or_more > 0
                && self.base_cost_count(owner.other(), p.by_text_opp_two_base_cost_or_more) < 2
            || p.don_x_less_than_opp > 0
                && u16::from(self.don_on_field(owner)) + u16::from(p.don_x_less_than_opp)
                    > u16::from(self.don_on_field(owner.other()))
            || p.don_x_or_less > 0 && self.don_on_field(owner) > p.don_x_or_less
            || p.hand_x_or_more > 0 && hand < usize::from(p.hand_x_or_more)
            || p.power_x_or_more > 0 && self.power(source) < p.power_x_or_more
            || p.leader_color_count_or_more > 0 && self.leader_color_count(owner) < usize::from(p.leader_color_count_or_more)
            || !p.leader_strike_type_required.is_empty()
                && !self.db.def(self.card(leader).card).attributes.iter().any(|a| p.leader_strike_type_required.contains(a)))
    }

    /// How many Characters of `owner` are rested (sim `CanUseV3Action` 3212). A Leader, a Stage and
    /// DON!! never count, and the card asking does when it is one.
    pub(crate) fn rested_characters(&self, owner: Seat) -> usize {
        self.zone_uids(owner, ZoneKind::Characters).iter().filter(|&&uid| self.card(uid).rested).count()
    }

    /// Sim `AnyCharacterCostXOrLessExists` 29490 with 0: some Character of one of `seats` has a
    /// current cost of 0. The cost never goes below 0, so this is exactly 0 (CR 1-3-6-2).
    pub(crate) fn any_character_cost_zero(&self, seats: impl IntoIterator<Item = Seat>) -> bool {
        seats
            .into_iter()
            .any(|seat| self.zone_uids(seat, ZoneKind::Characters).iter().any(|&uid| self.cost(uid) == 0))
    }

    /// Sim 4150: one of `seat`'s opponent's Characters, never a Leader, has a power now of `x` or
    /// more. A Character at a power below 0 is below any `x`.
    pub(crate) fn opp_character_power(&self, seat: Seat, x: i32) -> bool {
        self.zone_uids(seat.other(), ZoneKind::Characters).iter().any(|&uid| self.power(uid) >= x)
    }

    /// Sim `CountOfAttachedDon` 19375: the DON!! given to `owner`'s Leader and Characters, whichever
    /// card holds them. A Stage holds none.
    fn given_don(&self, owner: Seat) -> usize {
        [ZoneKind::Leader, ZoneKind::Characters]
            .into_iter()
            .flat_map(|z| self.zone_uids(owner, z).iter().copied())
            .map(|uid| usize::from(self.card(uid).don))
            .sum()
    }

    /// Sim `NumTopFacedownLife` 18324: the Life cards of `owner` counted from the top down to the
    /// first face-up one. A face-up card below a face-down one doesn't count.
    pub(crate) fn top_facedown_life(&self, owner: Seat) -> usize {
        self.zone_uids(owner, ZoneKind::Life).iter().take_while(|&&uid| !self.card(uid).face_up).count()
    }

    /// Sim `CharacterCostXOrMoreExists` 28425, for both players (`CanUseV3Action` 2801): some
    /// Character on either field has a current cost of `x` or more. The card asking counts too.
    pub(crate) fn any_character_costs(&self, x: u8) -> bool {
        Seat::BOTH.into_iter().any(|seat| {
            self.zone_uids(seat, ZoneKind::Characters)
                .iter()
                .any(|&uid| i16::from(self.cost(uid)) >= i16::from(x))
        })
    }

    /// Sim `CharacterCostXOrMoreExists` 29587: one of `owner`'s Characters has a current cost of `x`
    /// or more, the card asking included. A Leader and a Stage never count, and the sim's
    /// `AllyCostCount` is 0 for every card that uses it. The cost is read when an ability is queued
    /// or offered (2903) and live for a passive (3702).
    pub(crate) fn ally_character_costs(&self, owner: Seat, x: u8) -> bool {
        self.zone_uids(owner, ZoneKind::Characters)
            .iter()
            .any(|&uid| i16::from(self.cost(uid)) >= i16::from(x))
    }

    /// Sim `PlayerHasXCardsWithBasePowerXOrMore` 28477, called without the Leader (`CanUseV3Action`
    /// 3003): one of `owner`'s opponent's Characters has a base power of `x` or more.
    fn opponent_has_base_power(&self, owner: Seat, x: i32) -> bool {
        self.zone_uids(owner.other(), ZoneKind::Characters)
            .iter()
            .any(|&uid| self.base_power(uid) >= x)
    }

    /// Sim `V3PassiveInEffect`, which adds the ally count (3590) to the shared conditions.
    fn passive_in_effect(&self, source: Uid, action: &v3::Action) -> bool {
        let p = &action.proc;
        let owner = self.card(source).owner;
        let allies = || self.base_cost_count(owner, p.ally_base_cost_or_more);
        p.passive
            && self.conditions_hold(source, action)
            && (p.ally_base_cost_or_more == 0 || allies() >= usize::from(p.ally_cost_count.max(1)))
            && action
                .steps
                .first()
                .is_none_or(|first| self.first_step_leader_ok(owner, &first.details))
    }

    /// The Leader conditions of a passive's first step, which the sim reads along with the
    /// passive's own (`V3PassiveInEffect` 3403, 3419).
    fn first_step_leader_ok(&self, owner: Seat, d: &v3::Details) -> bool {
        let leader = self.zone_uids(owner, ZoneKind::Leader)[0];
        (d.leader_category_required.is_empty()
            || self.has_any_category(leader, &d.leader_category_required))
            && (d.leader_name_required.is_empty()
                || self.has_any_name(leader, &d.leader_name_required))
    }

    /// The first step's effect of each of `uid`'s passives in force, with its action index. The
    /// sim reads a passive's settings from its first step only.
    pub fn passives(&self, uid: Uid) -> impl Iterator<Item = (u8, &v3::Effect)> + '_ {
        self.passives_with(uid, |_| true)
    }

    /// As [`Game::passives`], keeping only the passives whose effect `wants` and testing that
    /// before the condition, as the sim does where it reads one setting (`GetCardV3CostChanges`
    /// 28739). A condition may read what the effect changes: OP17-095 reads every Character's
    /// current cost, its own included, so asking for its cost change mustn't evaluate it.
    pub(crate) fn passives_with(
        &self,
        uid: Uid,
        wants: impl Fn(&v3::Effect) -> bool + 'static,
    ) -> impl Iterator<Item = (u8, &v3::Effect)> + '_ {
        self.db
            .def(self.card(uid).card)
            .actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| a.steps.first().map(|s| (i, a, &s.effect)))
            .filter(move |(_, a, e)| wants(e) && self.passive_in_effect(uid, a))
            .map(|(i, _, e)| (i as u8, e))
    }

    /// Sim `CharacterBaseCostXOrMoreExists` 28451: `seat`'s Characters of printed cost `x` or more.
    fn base_cost_count(&self, seat: Seat, x: u8) -> usize {
        self.zone_uids(seat, ZoneKind::Characters)
            .iter()
            .filter(|&&uid| i16::from(self.db.def(self.card(uid).card).cost) >= i16::from(x))
            .count()
    }

    /// Sim `NumCategoryCharactersInPlay` 27905: how many of `seat`'s Characters have any of the types.
    /// A Character with two of them counts once; the card asking counts too, and a Leader or a Stage
    /// never does.
    pub(crate) fn characters_with_any_category(&self, seat: Seat, categories: &[u16]) -> usize {
        self.zone_uids(seat, ZoneKind::Characters)
            .iter()
            .filter(|&&uid| self.has_any_category(uid, categories))
            .count()
    }

    /// Sim `PlayerFieldIsOnlyCategories` 26516: `seat` has at least one Character, and each has one of
    /// the types. With no Characters it is false (`qa/OP17.txt` 346-349).
    pub(crate) fn field_is_only_categories(&self, seat: Seat, categories: &[u16]) -> bool {
        let chars = self.zone_uids(seat, ZoneKind::Characters);
        !chars.is_empty() && chars.iter().all(|&uid| self.has_any_category(uid, categories))
    }

    /// How many printed colours the Leader of `seat` has (sim 3895: 2 or more is multicoloured).
    pub(crate) fn leader_color_count(&self, seat: Seat) -> usize {
        let leader = self.zone_uids(seat, ZoneKind::Leader)[0];
        self.db.def(self.card(leader).card).colors.len()
    }

    /// Sim `PlayerFieldIsOnlyCounterless` 25324: at least one Character, none with a printed
    /// Counter (OP17-118 Q&A: with no Characters the condition fails).
    fn only_counterless(&self, seat: Seat) -> bool {
        let chars = self.zone_uids(seat, ZoneKind::Characters);
        !chars.is_empty()
            && chars
                .iter()
                .all(|&uid| self.db.def(self.card(uid).card).counter == 0)
    }

    /// Sim `AttackTargetIsInvalidDueToField` 9366: while a rested Character of `defending` has
    /// "your opponent can attack only this name" in force, the name it allows. With two such
    /// Characters standing, the opponent may attack either (the official answer on OP17-044 with
    /// P-067): the sim keeps the last found.
    pub(crate) fn only_attackable_names(&self, defending: Seat) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for &uid in self.zone_uids(defending, ZoneKind::Characters) {
            if self.card(uid).rested && self.passives(uid).any(|(_, e)| e.opponent_can_only_attack_my_name) {
                let name = self.db.def(self.card(uid).card).name.as_str();
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names
    }
}

#[cfg(test)]
mod tests {
    use optcg_cards::testing::test_db;
    use serde_json::json;

    use crate::ids::{Seat, ZoneKind};
    use crate::testing::{Scenario, uid};

    /// Sim `CanUseV3Action` 2637, 2645: a `temp` action ignores its card's negation and
    /// [Once Per Turn]; an ordinary one doesn't.
    #[test]
    fn a_temp_action_ignores_negation_and_once_per_turn() {
        let card = |id: &str, temp: bool| {
            let action = json!({ "temp": temp, "proc": { "OnPlay": true, "OncePerTurn": true },
                "steps": [{ "details": {}, "target": [], "effect": { "DrawCards": 1 } }] });
            let def =
                json!({ "cardType": 1, "characterName": id, "cardCost": 1, "actionV3s": [action] });
            format!("{id}\t{}\n", json!({ "cardDefinition": def }))
        };
        let leader = |id: &str| {
            let def =
                json!({ "cardType": 0, "characterName": id, "cardLife": 5, "cardPower": 5000 });
            format!("{id}\t{}\n", json!({ "cardDefinition": def }))
        };
        let db = test_db(
            &[
                leader("L1"),
                leader("L2"),
                card("TEMP", true),
                card("PLAIN", false),
            ]
            .concat(),
        );
        let mut g = Scenario::new(db, ["L1", "L2"])
            .deck(Seat::P0, &["PLAIN"])
            .deck(Seat::P1, &["PLAIN"])
            .field(Seat::P0, &["TEMP", "PLAIN"])
            .build();
        for (id, usable) in [("TEMP", true), ("PLAIN", false)] {
            let u = uid(&g, Seat::P0, ZoneKind::Characters, id);
            g.card_mut(u).silenced = true;
            g.card_mut(u).used = 1;
            assert_eq!(g.can_use_action(u, 0), usable, "{id}");
        }
    }
}
