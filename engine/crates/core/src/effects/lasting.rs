//! Changes that last past the step that makes them: to the end of the turn, to the end of someone's
//! next turn, or while a card is in play (sim `DoV3ActionStep` 746 to 2072, and the passives it
//! reads). Each change is a mark on the card it changes, so `Game::power`, `Game::cost` and
//! [`keywords::has_blocker`](crate::keywords::has_blocker) stay the one place each is read. Where
//! the marks end is in `Game::end_turn` and `Game::begin_turn`, which cite the sim's clearing code.

use optcg_cards::v3;

use super::ActiveEffect;
use crate::actions::DonSpot;
use super::actions::first;
use super::steps::Flow;
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

impl Game {
    /// Sim 746: the resolving player's opponent's Leader may not activate [On Play] effects for
    /// its owner until the end of that owner's turn.
    pub(super) fn opp_no_on_play(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.opp_no_on_play_to_turn_end {
            let leader = self.zone_uids(a.seat.other(), ZoneKind::Leader)[0];
            self.card_mut(leader).no_on_play = true;
        }
        None
    }

    /// Sim 1600: each chosen Character's cost goes up by the setting (down when it is negative),
    /// on top of what is already there.
    pub(super) fn change_cost(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = step.effect.change_cost;
        if n != 0 {
            self.each_on_field(a, |c| c.cost_change = c.cost_change.saturating_add(n));
        }
        None
    }

    /// Sim 1742, `ChangeCardCostToOppEnd` 12903: each chosen Character's cost goes up by the setting
    /// until the end of the next turn that isn't its owner's (`iCostChangeToOppEnd`). Given in a
    /// turn that isn't its owner's, by the words of a card that says "next turn" it lasts through
    /// that player's next one (D036).
    pub(super) fn change_cost_to_opp_end(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let n = step.effect.change_cost_to_opp_end;
        if n != 0 {
            let (turn, round) = (self.turn_player, self.gift_lasts_a_round(a.source));
            self.each_on_field(a, |c| {
                if c.owner == turn || !round {
                    c.cost_to_opp_end = c.cost_to_opp_end.saturating_add(n);
                } else {
                    c.cost_to_opp_end_later = c.cost_to_opp_end_later.saturating_add(n);
                }
            });
        }
        None
    }

    /// Sim 1780: the card's base power becomes the setting. The sim stores how far that is from
    /// the printed power and keeps the larger of two such changes (`ChangeCardBasePower` 8937).
    pub(super) fn set_base_power(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        let to = step.effect.set_base_power;
        if to == 0 {
            return None;
        }
        for &uid in first(a) {
            if self.on_field(uid) {
                let change = to - self.db.def(self.card(uid).card).power;
                let c = self.card_mut(uid);
                if c.base_power_change == 0 || c.base_power_change < change {
                    c.base_power_change = change;
                }
            }
        }
        None
    }

    /// Sim 1820.
    pub(super) fn gain_banish(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.gain_banish {
            self.each_on_field(a, |c| c.banish = true);
        }
        None
    }

    /// Sim 2047: each chosen Character stops being "just played", so it may attack now, the Leader
    /// too. Only `sick` goes; `first_turn` stays, as the sim's `bFirstTurn` does.
    pub(super) fn gain_rush(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.gain_rush {
            for &uid in first(a) {
                if self.on_field(uid) {
                    self.card_mut(uid).sick = false;
                    ev.push(Event::GainedRush { uid });
                }
            }
        }
        None
    }

    /// Sim 2144: each chosen Leader, Character or Stage stays as it is in its owner's next Refresh
    /// Phase, and so does a rested DON!! of the cost area. A card that has left the field gets
    /// nothing; the sim's index -1 would hit the Leader (`FindIndexOfDeployCard` 9605).
    pub(super) fn freeze(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if !step.effect.freeze {
            return None;
        }
        for &uid in first(a) {
            if self.on_board(uid) {
                self.card_mut(uid).frozen = true;
                ev.push(Event::Frozen { uid });
            }
        }
        for spot in Self::don_picks(a) {
            if let DonSpot::Rested { seat, .. } = spot {
                self.freeze_one_don(seat, ev);
            }
        }
        None
    }

    /// Whether the card's words say "until the end of your opponent's next turn" (D036): then a gift
    /// made in a turn that isn't its owner's lasts through that player's next turn. A card that says
    /// "next End Phase" ends it with the End Phase that comes first, as the sim does.
    pub(super) fn gift_lasts_a_round(&self, source: crate::ids::Uid) -> bool {
        let id = &self.db.def(self.card(source).card).id;
        super::GIFT_UNTIL_NEXT_TURN.contains(&id.as_str())
    }

    /// Sim 1838. See [`Game::gift_lasts_a_round`].
    pub(super) fn gain_blocker_to_opp_end(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.gain_blocker_to_opp_end {
            let (turn, round) = (self.turn_player, self.gift_lasts_a_round(a.source));
            self.each_on_field(a, |c| {
                if c.owner == turn || !round {
                    c.blocker_to_opp_end = true;
                } else {
                    c.blocker_to_opp_end_later = true;
                }
            });
        }
        None
    }

    /// Sim 2096: each chosen card may attack the opponent's active Characters until the next turn begins.
    pub(super) fn gain_can_attack_active(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.gain_can_attack_active {
            self.each_on_field(a, |c| c.can_attack_active = true);
        }
        None
    }

    /// Sim 2013.
    pub(super) fn gain_double_attack(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.gain_double_attack {
            self.each_on_field(a, |c| c.double_attack = true);
        }
        None
    }

    /// Sim 2072: negated until the end of the card's owner's turn.
    pub(super) fn silence_to_owners_end(
        &mut self,
        a: &ActiveEffect,
        step: &v3::Step,
        _ev: &mut Vec<Event>,
    ) -> Option<Flow> {
        if step.effect.silence_to_owners_end {
            self.each_on_field(a, |c| {
                c.silenced = true;
                c.silenced_to_end = true;
            });
        }
        None
    }

    /// For a table imported from the sim: sets the Character's cost change for the turn so that
    /// [`Game::cost`] gives `shown`, the cost the table lists for it (the sim writes `GetCardCost`
    /// 28800). The table doesn't say which effect changed the cost, and none is left to read: the
    /// change lasts to the end of the turn, as the sim's does (`CheckEndOfTurnActions` 23622).
    /// The options are worked out again, since a cost can change what may attack or be chosen.
    pub fn match_shown_cost(&mut self, uid: Uid, shown: i8) {
        if !self.in_zone(uid, ZoneKind::Characters) {
            return;
        }
        self.card_mut(uid).cost_change = 0;
        let without = i16::from(self.cost(uid));
        let change = (i16::from(shown) - without).clamp(i16::from(i8::MIN), i16::from(i8::MAX));
        self.card_mut(uid).cost_change = change as i8;
        self.decision = self.decide();
    }

    /// For a table imported from the sim: sets the power a Leader or Character gained this turn so
    /// that [`Game::power`] gives `shown`, the power the table lists for it (the sim writes
    /// `CardPower`), which holds what effects set its base power to, such as EB05-046 Yamato's 7000.
    /// The table can't say which part of the difference was for this battle only: all of it lasts
    /// to the end of the turn, so a battle that ends before then leaves the card stronger than the
    /// sim's would be. The options are worked out again.
    pub fn match_shown_power(&mut self, uid: Uid, shown: i32) {
        if !self.on_field(uid) {
            return;
        }
        self.card_mut(uid).power_this_turn = 0;
        let without = self.power(uid);
        self.card_mut(uid).power_this_turn = shown - without;
        self.decision = self.decide();
    }

    /// Sim `CanUseOnPlayAbilities` 32773, asked when `seat`'s card is played: its Leader's mark
    /// from [`Game::opp_no_on_play`], which a negated Leader keeps, or a Leader passive in force.
    pub(crate) fn on_plays_negated(&self, seat: Seat) -> bool {
        let leader = self.zone_uids(seat, ZoneKind::Leader)[0];
        self.card(leader).no_on_play || self.passives(leader).any(|(_, e)| e.no_on_plays)
    }

    /// Sim `CardIsImmuneToNoncombat` 13328, for the passive typed so far: a Character with
    /// `immune_to_noncombat` in force can't be K.O.'d by an effect. The sim doesn't look at whose
    /// effect it is, so the card's own owner can't K.O. it either, which its text ("by your
    /// opponent's effects") doesn't say. A battle K.O. isn't an effect and goes through.
    pub fn immune_to_noncombat_ko(&self, uid: Uid) -> bool {
        self.in_zone(uid, ZoneKind::Characters)
            && self.passives(uid).any(|(_, e)| e.immune_to_noncombat)
    }

    /// Sim `CardCantBeRemovedFromFieldViaOpponentEffects` 13265, for an effect whose card belongs to
    /// `remover`: a Character whose passive `immune_to_removal` is in force, and whose owner is
    /// not `remover`.
    pub(crate) fn immune_to_removal_by(&self, remover: Seat, card: Uid) -> bool {
        self.in_zone(card, ZoneKind::Characters)
            && self.card(card).owner != remover
            && self.passives(card).any(|(_, e)| e.immune_to_removal)
    }

    /// The above, read the way the removal steps read it (2099, 2244, 2444, 2475, and 4425 for what
    /// may be chosen): the effect's own card and the player resolving it are both read, so a step
    /// the opponent hands over (`ForceOpponent`) is that player removing their own Character,
    /// which is allowed. A refused card stays where it is and no effect counts it as removed.
    pub(crate) fn removal_refused(&self, a: &ActiveEffect, card: Uid) -> bool {
        self.immune_to_removal_by(self.card(a.source).owner, card) && a.seat != self.card(card).owner
    }

    /// Whether a K.O. step may choose `card` (sim `CheckCardIsViableTargetV3` 4421): no Character
    /// that an effect can't K.O. (`immune_to_noncombat_ko`) or can't remove. This read has no
    /// exception for a step handed to the other player, as `removal_refused` has.
    pub(crate) fn ko_refused_at_choice(&self, a: &ActiveEffect, card: Uid) -> bool {
        self.immune_to_noncombat_ko(card)
            || self.immune_to_removal_by(self.card(a.source).owner, card)
    }

    /// Whether the step moves chosen Characters off the field with the removal effects typed so far.
    pub(crate) fn removes_from_field(step: &v3::Step) -> bool {
        step.effect.trash_card
            || step.effect.send_to_hand
            || step.effect.send_to_deck_bottom
            || step.effect.send_to_top_life
            || step.effect.send_to_bottom_life
    }
}

#[cfg(test)]
mod tests {
    use optcg_cards::testing::real_db;

    use crate::actions::Action;
    use crate::ids::{Seat, Uid, ZoneKind};
    use crate::state::{CardState, Place};
    use crate::testing::{Scenario, uid};

    const P0: Seat = Seat::P0;
    const P1: Seat = Seat::P1;
    const FILLER: &str = "OP02-060";

    /// The marks this module's effects leave, all on at once.
    fn marked(c: &mut CardState) {
        c.silenced = true;
        c.silenced_to_end = true;
        c.cost_change = -2;
        c.base_power_change = 2000;
        c.banish = true;
        c.double_attack = true;
        c.can_attack_active = true;
        c.blocker_to_opp_end = true;
        c.no_on_play = true;
    }

    /// What a gift until the end of the opponent's next turn leaves, given now and given in a turn
    /// that isn't its owner's.
    fn gifts(c: &mut CardState) {
        c.power_to_opp_end = 2000;
        c.power_to_opp_end_later = 1000;
        c.blocker_to_opp_end_later = true;
    }

    fn game() -> (crate::state::Game, [Uid; 2], [Uid; 2]) {
        let g = Scenario::new(real_db(), ["OP09-081", "OP17-039"])
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .field(P0, &[FILLER])
            .field(P1, &[FILLER])
            .build();
        let chars = [
            uid(&g, P0, ZoneKind::Characters, FILLER),
            uid(&g, P1, ZoneKind::Characters, FILLER),
        ];
        let leaders = [g.zone(P0, ZoneKind::Leader)[0].0, g.zone(P1, ZoneKind::Leader)[0].0];
        (g, chars, leaders)
    }

    /// Where each mark ends, as the sim clears it: at the end of every turn (the cost and the
    /// negation for the turn), at the end of the turn of the card's owner (the negation that lasts
    /// that long, the Leader's [On Play] mark), at the end of any turn that isn't its owner's (the
    /// [Blocker] given to the opponent's turn end), and when the next turn begins (the base power,
    /// [Banish] and [Double Attack]).
    #[test]
    fn each_mark_ends_where_the_sim_clears_it() {
        let (mut g, [mine, theirs], [my_leader, their_leader]) = game();
        for u in [mine, theirs, my_leader, their_leader] {
            marked(g.card_mut(u));
        }
        g.apply(&Action::EndTurn).expect("P0 ends their turn");
        // It is P1's turn now: the base power, [Banish] and [Double Attack] are gone for both.
        for u in [mine, theirs, my_leader, their_leader] {
            let c = g.card(u);
            assert_eq!(
                (c.base_power_change, c.banish, c.double_attack, c.can_attack_active),
                (0, false, false, false),
                "{u}"
            );
            assert_eq!(c.cost_change, 0, "{u}: the cost lasted to the end of P0's turn");
        }
        let (c0, c1) = (g.card(mine), g.card(theirs));
        assert!(!c0.silenced && !c0.silenced_to_end, "P0's negation ended with P0's turn");
        assert!(c1.silenced && c1.silenced_to_end, "P1's lasts through P0's turn to the end of P1's");
        assert!(c0.blocker_to_opp_end, "P0's [Blocker] is for P1's turn");
        assert!(!c1.blocker_to_opp_end, "P1's was for P0's turn, which is over");
        assert!(!g.card(my_leader).no_on_play && g.card(their_leader).no_on_play);

        g.apply(&Action::EndTurn).expect("P1 ends their turn");
        for u in [mine, theirs, my_leader, their_leader] {
            let c = g.card(u);
            assert!(!c.silenced && !c.silenced_to_end && !c.blocker_to_opp_end && !c.no_on_play, "{u}");
        }
    }

    /// CR 3-1-6: a card that moves to another area is a new card, so no mark goes with it.
    #[test]
    fn a_card_that_leaves_the_field_loses_every_mark() {
        let (mut g, [mine, _], _) = game();
        marked(g.card_mut(mine));
        gifts(g.card_mut(mine));
        g.move_card(mine, ZoneKind::Hand, Place::Last);
        let c = g.card(mine);
        assert!(!c.silenced && !c.silenced_to_end && !c.banish && !c.double_attack && !c.can_attack_active);
        assert!(!c.blocker_to_opp_end && !c.no_on_play);
        assert_eq!((c.power_to_opp_end, c.power_to_opp_end_later, c.blocker_to_opp_end_later), (0, 0, false));
        assert_eq!((c.cost_change, c.base_power_change), (0, 0));
        g.decision = g.decide();
        g.assert_invariants();
    }

    /// Each place keeps its marks when a seat's copy renames the cards around it (`relabel`).
    #[test]
    fn a_seat_copy_keeps_each_places_marks() {
        let (mut g, [mine, theirs], [my_leader, _]) = game();
        marked(g.card_mut(mine));
        marked(g.card_mut(my_leader));
        gifts(g.card_mut(mine));
        gifts(g.card_mut(my_leader));
        g.card_mut(theirs).cost_change = 3;
        let copy = g.seat_copy(P1, 11);
        for u in [mine, my_leader] {
            let (a, b) = (g.card(u), copy.card(u));
            assert_eq!(
                (a.silenced, a.silenced_to_end, a.cost_change, a.base_power_change),
                (b.silenced, b.silenced_to_end, b.cost_change, b.base_power_change)
            );
            assert_eq!(
                (a.banish, a.double_attack, a.can_attack_active, a.blocker_to_opp_end, a.no_on_play),
                (b.banish, b.double_attack, b.can_attack_active, b.blocker_to_opp_end, b.no_on_play)
            );
            assert_eq!(
                (a.power_to_opp_end, a.power_to_opp_end_later, a.blocker_to_opp_end_later),
                (b.power_to_opp_end, b.power_to_opp_end_later, b.blocker_to_opp_end_later)
            );
        }
        assert_eq!(copy.card(theirs).cost_change, 3);
    }

    /// The Leader's [On Play] mark is read before its passive (sim 32777), so a negated Leader keeps
    /// it; the passive of OP09-081, which `V3PassiveInEffect` reads, goes with the negation.
    #[test]
    fn a_negated_leader_loses_its_passive_but_not_its_mark() {
        let (mut g, _, [my_leader, their_leader]) = game();
        assert!(g.on_plays_negated(P0), "OP09-081's passive");
        assert!(!g.on_plays_negated(P1));
        g.card_mut(my_leader).silenced = true;
        assert!(!g.on_plays_negated(P0), "negated: its passive is off");
        g.card_mut(their_leader).no_on_play = true;
        g.card_mut(their_leader).silenced = true;
        assert!(g.on_plays_negated(P1), "the mark stays whatever the Leader's effects");
    }

    /// Both immunities are passives, so a card whose effects are negated has neither.
    #[test]
    fn a_negated_card_has_no_immunity() {
        let g = Scenario::new(real_db(), ["OP09-081", "OP17-039"])
            .deck(P0, &[FILLER; 8])
            .deck(P1, &[FILLER; 8])
            .field(P0, &["OP09-086", "OP10-082"])
            .field(P1, &["OP09-093"])
            .build();
        let (burgess, kuzan) = (
            uid(&g, P0, ZoneKind::Characters, "OP09-086"),
            uid(&g, P0, ZoneKind::Characters, "OP10-082"),
        );
        let remover = uid(&g, P1, ZoneKind::Characters, "OP09-093");
        let by_remover = g.fresh_effect(remover, 0);
        let mut g = g;
        assert!(g.immune_to_noncombat_ko(burgess) && g.removal_refused(&by_remover, kuzan));
        g.card_mut(burgess).silenced = true;
        g.card_mut(kuzan).silenced = true;
        assert!(!g.immune_to_noncombat_ko(burgess));
        assert!(!g.removal_refused(&by_remover, kuzan));
    }
}
