//! Passive ("permanent") effects (CR 8-1-3-3) and the conditions an action needs: the sim's
//! `V3PassiveInEffect` 3108 and the part of `CanUseV3Action` 2633 it shares. Passives are read from
//! the table whenever a rule needs them and never stored, so one whose condition stops holding stops
//! applying at once.

use optcg_cards::v3;

use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

impl Game {
    /// The conditions both the passive check and `CanUseV3Action` read. Neither [Once Per Turn]
    /// nor DON!! is among them: the passive check doesn't read those.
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
            || p.hand_x_or_less > 0 && hand > usize::from(p.hand_x_or_less)
            || p.field_is_only_counterless && !self.only_counterless(owner)
            || p.my_hand_trashed && !self.history[owner.index()].hand_trashed
            || !p.leader_category_required.is_empty()
                && !self.has_any_category(leader, &p.leader_category_required)
            || !p.leader_name_required.is_empty()
                && !self.has_any_name(leader, &p.leader_name_required))
    }

    /// Sim `V3PassiveInEffect`, which adds the ally count (3590) to the shared conditions.
    fn passive_in_effect(&self, source: Uid, action: &v3::Action) -> bool {
        let p = &action.proc;
        let owner = self.card(source).owner;
        let allies = || self.base_cost_count(owner, p.ally_base_cost_or_more);
        p.passive
            && self.conditions_hold(source, action)
            && (p.ally_base_cost_or_more == 0 || allies() >= usize::from(p.ally_cost_count.max(1)))
    }

    /// The first step's effect of each of `uid`'s passives in force, with its action index. The
    /// sim reads a passive's settings from its first step only.
    pub(crate) fn passives(&self, uid: Uid) -> impl Iterator<Item = (u8, &v3::Effect)> + '_ {
        self.db
            .def(self.card(uid).card)
            .actions
            .iter()
            .enumerate()
            .filter(move |(_, a)| self.passive_in_effect(uid, a))
            .filter_map(|(i, a)| a.steps.first().map(|s| (i as u8, &s.effect)))
    }

    /// Sim `CharacterBaseCostXOrMoreExists` 28451: `seat`'s Characters of printed cost `x` or more.
    fn base_cost_count(&self, seat: Seat, x: u8) -> usize {
        self.zone_uids(seat, ZoneKind::Characters)
            .iter()
            .filter(|&&uid| i16::from(self.db.def(self.card(uid).card).cost) >= i16::from(x))
            .count()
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
    /// "your opponent can attack only this name" in force, the name it allows (the last found).
    pub(crate) fn only_attackable_name(&self, defending: Seat) -> Option<&str> {
        self.zone_uids(defending, ZoneKind::Characters)
            .iter()
            .rev()
            .find(|&&uid| {
                self.card(uid).rested
                    && self
                        .passives(uid)
                        .any(|(_, e)| e.opponent_can_only_attack_my_name)
            })
            .map(|&uid| self.db.def(self.card(uid).card).name.as_str())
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
