//! Replacement ("instead") effects that keep a Character on the field (CR 8-1-3-4), as the sim's
//! `QueueUpPreTrashAction` 17737, `QueueUpPreBounceAction` 17825 and `QueueUpPreDeckBottomAction`
//! 17672 run them. Where an effect would move a Character off the field and its owner has a
//! replacement that applies, the move waits as a [`Save`] and the replacement is queued for the
//! owner, numbered 20 below the current stack so it goes first (`QueueUpV3ActionDetailed` 10543);
//! the resolving effect steps aside at its next step (`V3ActionSwitchedToReplacementEffect` 15961).
//! A replacement whose step runs saves every waiting move it covers; a move no waiting replacement
//! covers any more is carried out.
//!
//! Only these three moves exist: no typed effect K.O.s a Character or adds one to Life, so the
//! data's Life and K.O. replacement settings never meet their removal yet.

use optcg_cards::v3;

use super::steps::Flow;
use super::{ActiveEffect, Arrange, ArrangeKind, PendingEffect};
use crate::events::Event;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::{Game, Place};

/// How far below the current stack a replacement is numbered (sim 10545).
const REPLACEMENT_STACK: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Removal {
    Trash,
    Bounce,
    DeckBottom,
}

impl Removal {
    /// The replacement settings that cover this move: of the card itself, and of any of its
    /// owner's Characters.
    fn flags(self, p: &v3::Proc) -> (bool, bool) {
        match self {
            Removal::Trash => (p.pre_trash, p.pre_ally_trash),
            Removal::Bounce => (p.pre_bounce, p.pre_ally_bounce),
            Removal::DeckBottom => (p.pre_deck_bottom, p.pre_ally_deck_bottom),
        }
    }

    fn destination(self) -> ZoneKind {
        match self {
            Removal::Trash => ZoneKind::Trash,
            Removal::Bounce => ZoneKind::Hand,
            Removal::DeckBottom => ZoneKind::Deck,
        }
    }
}

/// A Character's move off the field, waiting for its owner's replacement effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Save {
    pub card: Uid,
    pub removal: Removal,
    /// Who controls the effect moving it, for "by your opponent's effect".
    pub remover: Seat,
    /// The effect moving it: its card and action.
    pub source: Uid,
    pub action: u8,
}

impl ActiveEffect {
    /// The player whose effect this is: a step handed to the other player is still the effect of
    /// the player who handed it over.
    pub(crate) fn controller(&self) -> Seat {
        if self.forced {
            self.seat.other()
        } else {
            self.seat
        }
    }
}

impl Game {
    /// Whether action `i` of `saver` replaces the move `s` (sim `AllyMatchesPreConditions` 17890,
    /// and the card's own settings in each `QueueUpPre*Action`).
    pub(crate) fn covers(&self, saver: Uid, i: u8, s: &Save) -> bool {
        let p = &self.action_of(saver, i).proc;
        let owner = self.card(s.card).owner;
        let (own, ally) = s.removal.flags(p);
        let category =
            p.pre_ally_category.is_empty() || self.has_any_category(s.card, &p.pre_ally_category);
        self.card(saver).owner == owner
            && self.on_field(saver)
            && !(p.only_opp_actions && s.remover == owner)
            && (own && saver == s.card || ally && category)
    }

    /// CR 8-1-3-4-5: a replacement that can't be carried out isn't offered (OP17-045 Q&A: with 1
    /// card in hand, Kyo's "trash 2 cards instead" can't be chosen). Its first step must run and its
    /// first target slot must be fillable, whether or not the data marks the step required.
    fn can_carry_out(&self, saver: Uid, i: u8) -> bool {
        let fresh = self.fresh_effect(saver, i);
        let Some(step) = self.action_of(saver, i).steps.first().cloned() else {
            return true;
        };
        let need = step
            .targets
            .first()
            .map_or(0, |t| usize::from(t.target_count));
        self.can_use_step(&fresh) && self.viable_targets(&step, &fresh).len() >= need
    }

    /// Called where the effect `a` would move `card`, a Character, off the field. Queues the
    /// owner's replacements that apply and returns whether the move waits for them.
    pub(super) fn offer_replacements(
        &mut self,
        a: &ActiveEffect,
        card: Uid,
        removal: Removal,
    ) -> bool {
        let owner = self.card(card).owner;
        let save = Save {
            card,
            removal,
            remover: a.controller(),
            source: a.source,
            action: a.action,
        };
        let savers: Vec<Uid> = [ZoneKind::Leader, ZoneKind::Characters]
            .into_iter()
            .flat_map(|z| self.zone_uids(owner, z).to_vec())
            .collect();
        let mut waits = false;
        for saver in savers {
            for i in 0..self.db.def(self.card(saver).card).actions.len() as u8 {
                if !self.covers(saver, i, &save)
                    || !self.can_use_action(saver, i)
                    || !self.can_carry_out(saver, i)
                {
                    continue;
                }
                waits = true;
                if !self.is_queued(saver, i) {
                    let stack = self.effects.stack - REPLACEMENT_STACK;
                    self.effects.pending.push(PendingEffect {
                        source: saver,
                        action: i,
                        seat: owner,
                        stack,
                        resume: None,
                    });
                }
            }
        }
        if waits {
            self.effects.saves.push(save);
        }
        waits
    }

    /// Whether a waiting or resolving replacement still covers `s`.
    fn save_is_covered(&self, s: &Save) -> bool {
        let pending = self
            .effects
            .pending
            .iter()
            .filter(|p| p.resume.is_none())
            .any(|p| self.covers(p.source, p.action, s));
        let active = self
            .effects
            .active
            .as_ref()
            .is_some_and(|a| self.covers(a.source, a.action, s));
        pending || active
    }

    /// The replacement `a` ran a step: the moves it covers don't happen (sim
    /// `DoV3AllyCharacterPreKOEffects` 18214, `DoV3SelfPreKOEffects` 18199).
    pub(super) fn apply_replacement(&mut self, a: &ActiveEffect) {
        let saves = std::mem::take(&mut self.effects.saves);
        self.effects.saves = saves
            .into_iter()
            .filter(|s| !self.covers(a.source, a.action, s))
            .collect();
    }

    /// Carries out each waiting move no replacement covers any more, as the sim's
    /// `ResolvePending*` 13604-13740 do once the last replacement for it ends: from the end of the
    /// save queue back. Two or more Characters of the other player put at the bottom of their deck
    /// together are theirs to order (CR 3-1-7, D013), laid out in the sim's order: the removing
    /// effect comes back only for that question.
    pub(crate) fn carry_out_saves(&mut self, ev: &mut Vec<Event>) {
        let saves = std::mem::take(&mut self.effects.saves);
        let (waiting, due): (Vec<Save>, Vec<Save>) =
            saves.into_iter().partition(|s| self.save_is_covered(s));
        self.effects.saves = waiting;
        let mut bottomed: [Vec<Save>; 2] = Default::default();
        for s in due.into_iter().rev() {
            if !self.in_zone(s.card, ZoneKind::Characters) {
                continue;
            }
            self.move_noted(s.card, s.removal.destination(), Place::Last, ev);
            if s.removal == Removal::DeckBottom {
                bottomed[self.card(s.card).owner.index()].push(s);
            }
        }
        for (owner, group) in Seat::BOTH.into_iter().zip(bottomed) {
            let cards: Vec<Uid> = group.iter().map(|s| s.card).collect();
            match group.first() {
                Some(s) if cards.len() >= 2 && owner != s.remover => {
                    // One question at a time: a second owner's group would replace this one, and no
                    // card today bottoms 2+ Characters of both players in one call.
                    debug_assert!(
                        self.effects.active.is_none(),
                        "two owners each need an ordering question in one call"
                    );
                    self.effects.active = Some(ActiveEffect {
                        seat: s.remover,
                        arrange: Some(Arrange {
                            left: cards,
                            placed: Vec::new(),
                            kind: ArrangeKind::InPlace,
                            resume: Flow::Ended,
                        }),
                        ..self.fresh_effect(s.source, s.action)
                    });
                }
                _ => self.hide_order(&cards),
            }
        }
    }
}
