//! Replacement ("instead") effects that keep a Character on the field (CR 8-1-3-4), as the sim's
//! `QueueUpPreTrashAction` 17737, `QueueUpPreBounceAction` 17825 and `QueueUpPreDeckBottomAction`
//! 17672 run them. Where an effect would move a Character off the field and its owner has a
//! replacement that applies, the move waits as a [`Save`] and the replacement is queued for the
//! owner, numbered 20 below the current stack so it goes first (`QueueUpV3ActionDetailed` 10543);
//! the resolving effect steps aside at its next step (`V3ActionSwitchedToReplacementEffect` 15961).
//! A replacement that runs to its end saves every waiting move it covers (until then the moves stay
//! waiting, and a Cancel lets them happen); a move no waiting replacement
//! covers any more is carried out.
//!
//! A K.O. by an effect (sim 2144, 2183) is the fourth move. With no replacement it waits in the
//! K.O. queue ([`Effects::ko_queue`]) only until its step is done: then its [On K.O.] effects are
//! queued and it goes to the trash (CR 10-2-1-2, 2-8-3), before the effect's next step. While a K.O.
//! replacement of the step waits, the queue waits for it (Q&A OP11-001). Only a K.O. replacement
//! holds the step's other K.O.s: no card of 1.46b has a trash or bounce replacement beside a K.O. in
//! one step. The sim holds its `lgo_KOQueue` to the effect's end (`ResolvePendingKOs` 13745; entry D083).
//! A Character added to the top of its owner's Life (`SendToTopLife`) is the fifth move, and one added
//! to the bottom (`SendToBottomLife`) the sixth. A K.O. in battle isn't an effect's: only `PreKO`
//! covers it (sim `QueueUpPreKOAction` 18997), and none of the "by an effect" replacements does (the
//! seven of the tested list and Cracker, sim 19010).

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
    /// A K.O. by an effect: it goes to the trash, after its [On K.O.] effects are queued.
    Ko,
    /// Added to the top of its owner's Life (ST07-017, ST13-001, Gastino).
    ToLife,
    /// Added to the bottom of its owner's Life (OP11-116, Slam Gibson).
    ToBottomLife,
    /// A K.O. in battle (sim 27411): only `PreKO` covers it, and no [On K.O.] effect that reads the
    /// effect's owner (`OnKOEffectOnly`) fires after it.
    BattleKo,
    /// 1 damage an effect would deal to the Leader `card` (sim `QueueUpPreDamageAction` with
    /// `bForceDamage`). Not refused: dealt when no replacement waits any more.
    Damage,
    /// The damage of the attack on the Leader `card`, whose powers were compared and won: the battle waits in
    /// `Step::DamageWaits`, which resolves it.
    BattleDamage,
}

impl Removal {
    /// The replacement settings that cover this move: of the card itself, and of any of its
    /// owner's Characters.
    fn flags(self, p: &v3::Proc) -> (bool, bool) {
        match self {
            Removal::Trash => (p.pre_trash, p.pre_ally_trash),
            Removal::Bounce => (p.pre_bounce, p.pre_ally_bounce),
            Removal::DeckBottom => (p.pre_deck_bottom, p.pre_ally_deck_bottom),
            Removal::Ko => (p.pre_ko_effect_only || p.pre_ko, p.pre_ally_ko_effect_only),
            Removal::BattleKo => (p.pre_ko, false),
            Removal::ToLife => (p.pre_send_to_top_life, p.pre_ally_send_to_top_life),
            Removal::ToBottomLife => (p.pre_send_to_bottom_life, p.pre_ally_send_to_bottom_life),
            Removal::Damage | Removal::BattleDamage => (false, p.pre_take_damage),
        }
    }

    /// Damage, which keeps no card on the field and never stands in the sim's save queue.
    pub(crate) fn is_damage(self) -> bool {
        matches!(self, Removal::Damage | Removal::BattleDamage)
    }

    fn destination(self) -> ZoneKind {
        match self {
            Removal::Trash | Removal::Ko | Removal::BattleKo => ZoneKind::Trash,
            Removal::ToLife | Removal::ToBottomLife => ZoneKind::Life,
            Removal::Bounce | Removal::Damage | Removal::BattleDamage => ZoneKind::Hand,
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
    /// The step of that effect, for the record of which steps acted.
    pub step: u8,
    /// For a move to the Life: whether the card lies face up, and whether both seats know it. A
    /// replacement that is declined lays it down as the move said, not always face up as the sim does
    /// (`EndActionEarlyV3` 25232, 25243: check 1.6; entry D051).
    pub face_up: bool,
    pub shown: bool,
}

impl Save {
    fn of(a: &ActiveEffect, card: Uid, removal: Removal) -> Save {
        Save {
            card,
            removal,
            remover: a.controller(),
            source: a.source,
            action: a.action,
            step: a.step as u8,
            face_up: false,
            shown: false,
        }
    }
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
    /// Whether action `i` of `saver` replaces the move `s` once the effect has run (sim
    /// `DoV3AllyCharacterPreKOEffects` 19306, `AllyMatchesPreConditions` 17890, and the card's own
    /// settings in each `QueueUpPre*Action`). The saver needn't be on the field: its price may
    /// have been itself.
    pub(crate) fn covers_move(&self, saver: Uid, i: u8, s: &Save) -> bool {
        let (own, ally) = self.covers_by(saver, i, s);
        own || ally
    }

    /// How action `i` of `saver` covers the move `s`: by its own card's setting, or by the setting
    /// for any of its owner's Characters.
    fn covers_by(&self, saver: Uid, i: u8, s: &Save) -> (bool, bool) {
        let p = &self.action_of(saver, i).proc;
        let owner = self.card(s.card).owner;
        let (own, ally) = s.removal.flags(p);
        let category =
            p.pre_ally_category.is_empty() || self.has_any_category(s.card, &p.pre_ally_category);
        let applies = self.card(saver).owner == owner && !(p.only_opp_actions && s.remover == owner);
        // Sim `AllyMatchesPreConditions` 18986: the Character that would go has a printed power, with
        // the changes of its base, of at most this (no DON!!, no gift); 0 is no limit.
        let power = p.pre_ally_original_power_or_lower == 0
            || self.base_power(s.card) <= p.pre_ally_original_power_or_lower;
        (applies && own && saver == s.card, applies && ally && category && power)
    }

    /// Whether the sim's save queue (`lgo_SaveQueue`) holds the card of `s`: only a replacement for
    /// the owner's Characters puts it there (`QueueUpPreBounceAction` 18917 and its kin), never one
    /// for its own card.
    fn is_in_save_queue(&self, s: &Save) -> bool {
        if s.removal.is_damage() {
            return false;
        }
        let pending = self.effects.pending.iter().filter(|p| p.resume.is_none()).map(|p| (p.source, p.action));
        let active = self.effects.active.iter().map(|a| (a.source, a.action));
        pending.chain(active).any(|(saver, i)| self.covers_by(saver, i, s).1)
    }

    /// The Characters the sim's table names as waiting to be saved, each once.
    pub(crate) fn save_queue(&self) -> impl Iterator<Item = Uid> + '_ {
        self.effects.saves.iter().filter(|s| self.is_in_save_queue(s)).map(|s| s.card)
    }

    /// Whether action `i` of `saver` can still be used to replace the move `s`: it covers the move
    /// and the saver is on the field.
    pub(crate) fn covers(&self, saver: Uid, i: u8, s: &Save) -> bool {
        self.on_field(saver) && self.covers_move(saver, i, s)
    }

    /// CR 8-1-3-4-5: a replacement that can't be carried out isn't offered (OP17-045 Q&A: with 1
    /// card in hand, Kyo's "trash 2 cards instead" can't be chosen). Its first step must run and its
    /// first target slot must be fillable, whether or not the data marks the step required; and the
    /// cards it must place from the trash, in whatever step it asks for them, must be there (Koby
    /// OP11-001 with 2 cards in the trash, Q&A: "No, you cannot"). A card
    /// of the hand is counted by the cards the hand holds, not by those that fit the target's
    /// filter: Vista's "trash 1 card with a type including Whitebeard Pirates" is asked whenever the
    /// hand holds a card, since a question that was missing for a hand with no such card would tell the
    /// opponent what the hand holds (check question 2). Only Cancel is left then.
    fn can_carry_out(&self, saver: Uid, i: u8) -> bool {
        let fresh = self.fresh_effect(saver, i);
        let Some(step) = self.action_of(saver, i).steps.first().cloned() else {
            return true;
        };
        let first = step.targets.first();
        let need = first.map_or(0, |t| usize::from(t.target_count));
        let have = match first {
            Some(t) if t.hand_card && t.friendly_only => self.zone_uids(self.card(saver).owner, ZoneKind::Hand).len(),
            // "Rest 2 of your cards" may be paid with DON!!: each active DON!! counts, not each kind of them.
            Some(t) if t.don_area_card => self.viable_targets(&step, &fresh).len() + self.don_pool(t, self.card(saver).owner),
            _ => self.viable_targets(&step, &fresh).len(),
        };
        self.can_use_step(&fresh)
            && have >= need
            && !self.trash_price_unpaid(saver, i, self.action_of(saver, i), false)
    }

    /// Called where the effect `a` would move `card`, a Character, off the field. Queues the
    /// owner's replacements that apply and returns whether the move waits for them.
    pub(super) fn offer_replacements(
        &mut self,
        a: &ActiveEffect,
        card: Uid,
        removal: Removal,
    ) -> bool {
        self.offer_save(Save::of(a, card, removal))
    }

    /// [`Game::offer_replacements`] for a move to the Life, which remembers how the card lies.
    pub(super) fn offer_life_replacements(
        &mut self,
        a: &ActiveEffect,
        card: Uid,
        removal: Removal,
        face_up: bool,
        shown: bool,
    ) -> bool {
        self.offer_save(Save { face_up, shown, ..Save::of(a, card, removal) })
    }

    fn offer_save(&mut self, save: Save) -> bool {
        let owner = self.card(save.card).owner;
        // The sim queues the removed card's own replacement ("this Character would be removed ...") first, then
        // the Leader's, then the Characters' by place (1.46b 18764, 18997). A replacement for any of the owner's
        // Characters is no own one, also when its card is the removed one: two Kyo go by place (1.46b game 100).
        let mut savers: Vec<Uid> = [ZoneKind::Leader, ZoneKind::Characters]
            .into_iter()
            .flat_map(|z| self.zone_uids(owner, z).to_vec())
            .collect();
        savers.sort_by_key(|&u| {
            let n = self.db.def(self.card(u).card).actions.len() as u8;
            !(0..n).any(|i| self.covers_by(u, i, &save).0)
        });
        // Numbered 20 below the current stack (sim), unless that isn't below where the resolving effect that waits for it
        // steps aside (10 below its own number): then 20 below the effect's own number. That happens to every effect
        // that meets a second replacement after it resumed, and to one numbered far below the current stack; numbered
        // above, the effect would come back first, step aside again and wrap to the back of the queue (review of fix
        // round 1, C1). So the replacement, then the rest of its effect, then the waiting effects (CR 8-1-3-4, 8-6-1-1).
        let mut base = self.effects.stack - REPLACEMENT_STACK;
        if let Some(a) = &self.effects.active
            && base >= a.stack.wrapping_sub(super::steps::ASIDE_STACK)
        {
            base = a.stack.wrapping_sub(REPLACEMENT_STACK);
        }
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
                    // CR 8-1-3-4-2: the card's own replacement is applied before the others.
                    let own = self.covers_by(saver, i, &save).0;
                    let stack = base.wrapping_sub(u32::from(own));
                    self.effects.pending.push(PendingEffect {
                        source: saver,
                        action: i,
                        seat: owner,
                        stack,
                        resume: None,
                        chance: false,
                    });
                }
            }
        }
        if waits {
            self.effects.saves.push(save);
        }
        waits
    }

    /// Where the effect `a` would deal 1 damage to `victim`: their "would take damage" replacements are
    /// queued, and the damage waits for them (sim `QueueUpPreDamageAction` 28947 with `bForceDamage`).
    /// Returns whether it waits.
    pub(super) fn offer_damage_save(&mut self, a: &ActiveEffect, victim: Seat) -> bool {
        let leader = self.zone_uids(victim, ZoneKind::Leader)[0];
        self.offer_save(Save::of(a, leader, Removal::Damage))
    }

    /// Sim `ResolveAttack` 28969: the attack of `attacker` on the Leader `defender` won, and its owner's
    /// "would take damage" replacements are queued before anything is dealt, once for every damage the attack
    /// deals ([Double Attack]'s two included, Q&A EB05-052). Returns whether the damage waits for them.
    pub(crate) fn offer_battle_damage(&mut self, attacker: Uid, defender: Uid) -> bool {
        self.offer_save(Save {
            card: defender,
            removal: Removal::BattleDamage,
            remover: self.card(attacker).owner,
            source: attacker,
            action: 0,
            step: 0,
            face_up: false,
            shown: false,
        })
    }

    /// The attack's damage waits no more: whether it is still to be dealt (no replacement kept it), which
    /// takes it out of the waiting moves.
    pub(crate) fn take_battle_damage(&mut self) -> bool {
        let at = self.effects.saves.iter().position(|s| s.removal == Removal::BattleDamage);
        at.map(|i| self.effects.saves.remove(i)).is_some()
    }

    /// Sim 2160-2170: the effect `a` K.O.s `card`. Either a replacement effect of its owner is
    /// offered, and the K.O. waits for it, or the card joins the K.O. queue, to be K.O.'d when
    /// the step is done ([`Game::carry_out_kos`]).
    pub(super) fn queue_ko(&mut self, a: &ActiveEffect, card: Uid) {
        if !self.offer_replacements(a, card, Removal::Ko) && !self.effects.ko_queue.iter().any(|s| s.card == card) {
            self.effects.ko_queue.push(Save::of(a, card, Removal::Ko));
        }
    }

    /// Sim 27411: `defender`, a Character, loses a battle to `attacker`. Its owner's `PreKO`
    /// replacements are offered with the attacker's owner as the remover, and the K.O. waits for them
    /// ([`Removal::BattleKo`]); the battle is over meanwhile, as the sim's table has it (28935,
    /// `ResetActionPhase` 9552). Returns whether it waits.
    pub(crate) fn offer_battle_replacements(&mut self, attacker: Uid, defender: Uid) -> bool {
        self.offer_save(Save {
            card: defender,
            removal: Removal::BattleKo,
            remover: self.card(attacker).owner,
            source: attacker,
            action: 0,
            step: 0,
            face_up: false,
            shown: false,
        })
    }

    /// Sim `StillResolvingPreKO` 13558: a replacement effect for a K.O. still waits, or is the one
    /// resolving now, so the K.O. queue isn't carried out yet.
    fn ko_replacement_waits(&self) -> bool {
        let pending = self.effects.pending.iter().map(|p| (p.source, p.action));
        pending.chain(self.effects.active.iter().map(|a| (a.source, a.action))).any(|(source, action)| {
            let proc = &self.action_of(source, action).proc;
            proc.pre_ko || proc.pre_ko_effect_only || proc.pre_ally_ko_effect_only
        })
    }

    /// The K.O. queue is carried out, from its end back as the sim's `ResolvePendingKOs` does,
    /// unless a K.O. replacement waits.
    pub(super) fn carry_out_kos(&mut self, ev: &mut Vec<Event>) {
        if !self.ko_replacement_waits() {
            for save in std::mem::take(&mut self.effects.ko_queue).into_iter().rev() {
                self.ko_now(save, ev);
            }
        }
    }

    /// The Characters the last effect to K.O. at its own steps K.O.'d there. The replay reads them where the sim kept
    /// those Characters on the field until the effect's end (entry D083).
    pub fn effect_kos(&self) -> Option<super::EffectKos> {
        let (first, _) = self.effects.kod.first()?;
        Some(super::EffectKos {
            card: first.source,
            action: first.action,
            cards: self.effects.kod.iter().map(|(s, don)| (s.card, *don)).collect(),
        })
    }

    /// Sim `ResolvePendingKOs` 13745 for one Character: its [On K.O.] effects are queued while it is
    /// still on the field (`QueueUpOnKOActions` 26312), then it goes to the trash. Already gone
    /// (13752): nothing.
    fn ko_now(&mut self, save: Save, ev: &mut Vec<Event>) {
        let card = save.card;
        if self.in_zone(card, ZoneKind::Characters) {
            if save.removal == Removal::Ko {
                if self.effects.kod.first().is_some_and(|(k, _)| (k.source, k.action) != (save.source, save.action)) {
                    self.effects.kod.clear();
                }
                self.effects.kod.push((save, self.card(card).don));
            }
            let in_battle = save.removal == Removal::BattleKo;
            // Sim 27485: an [On K.O.] that only an effect of the other player starts is never queued
            // after a battle; the effect's owner is the remover (check 1.12).
            let by_effect = (!in_battle).then_some(save.remover);
            self.queue_on_ko(card, by_effect);
            self.queue_ko_watchers(card);
            self.move_noted(card, ZoneKind::Trash, Place::Last, ev);
            ev.push(Event::KOd { uid: card });
            if !in_battle {
                self.note_acted(save.source, save.action, save.step);
            }
        }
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
            .is_some_and(|a| self.covers_move(a.source, a.action, s));
        pending || active
    }

    /// The replacement `a` ran to its end: the moves it covers don't happen (sim
    /// `DoV3AllyCharacterPreKOEffects` 19306, `DoV3SelfPreKOEffects` 19291, from `FinalizeV3Action` 16997).
    pub(super) fn apply_replacement(&mut self, a: &ActiveEffect) {
        let saves = std::mem::take(&mut self.effects.saves);
        let before = saves.len();
        self.effects.saves = saves
            .into_iter()
            .filter(|s| !self.covers_move(a.source, a.action, s))
            .collect();
        let action = self.action_of(a.source, a.action);
        let (timing, last) = (super::order::effect_is_timing(action), action.steps.len().saturating_sub(1));
        if self.effects.saves.len() < before {
            self.note_acted(a.source, a.action, super::order::REPLACED);
            if timing {
                self.note_acted(a.source, a.action, last as u8);
            }
        }
    }

    /// Carries out each waiting move no replacement covers any more, as the sim's
    /// `ResolvePending*` 13604-13740 do once the last replacement for it ends: from the end of the
    /// save queue back. Two or more Characters of the other player put at the bottom of their deck
    /// together are theirs to order (CR 3-1-7, D013), laid out in the sim's order: the removing
    /// effect comes back only for that question.
    pub(crate) fn carry_out_saves(&mut self, ev: &mut Vec<Event>) {
        let saves = std::mem::take(&mut self.effects.saves);
        // The attack's damage waits for its battle step, which deals it (`Step::DamageWaits`).
        let (waiting, due): (Vec<Save>, Vec<Save>) =
            saves.into_iter().partition(|s| s.removal == Removal::BattleDamage || self.save_is_covered(s));
        self.effects.saves = waiting;
        // A card whose own replacement was declined is K.O.'d in the Cancel itself (`EndActionEarlyV3`), before the
        // rest of the K.O. queue is resolved (`ResolveAction` 14891): it lands in the trash first (P-071 Marco
        // among the Characters of OP08-119 Kaido and Linlin's "K.O. all other Characters", run 8 game 238).
        let (own, due): (Vec<Save>, Vec<Save>) = due.into_iter().partition(|s| {
            matches!(s.removal, Removal::Ko | Removal::BattleKo)
                && (0..self.db.def(self.card(s.card).card).actions.len() as u8).any(|i| self.covers_by(s.card, i, s).0)
        });
        for s in own.into_iter().rev() {
            self.ko_now(s, ev);
        }
        self.carry_out_kos(ev);
        let mut bottomed: [Vec<Save>; 2] = Default::default();
        for s in due.into_iter().rev() {
            if matches!(s.removal, Removal::Ko | Removal::BattleKo) {
                self.ko_now(s, ev);
                continue;
            }
            if s.removal == Removal::Damage {
                // CR 8-1-3-4-1: the replacement wasn't used, so the damage happens.
                self.effect_damage(self.card(s.card).owner, s.remover, ev);
                self.note_acted(s.source, s.action, s.step);
                continue;
            }
            if !self.in_zone(s.card, ZoneKind::Characters) {
                continue;
            }
            if matches!(s.removal, Removal::ToLife | Removal::ToBottomLife) {
                self.add_to_life(s.card, s.face_up, s.shown, s.removal == Removal::ToLife, ev);
            } else {
                self.move_noted(s.card, s.removal.destination(), Place::Last, ev);
            }
            self.note_acted(s.source, s.action, s.step);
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
