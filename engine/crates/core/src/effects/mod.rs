//! Card effects as the sim runs its V3 effect data (1.45a `GameplayLogicScript.cs`): the effects
//! waiting to resolve (`acaPending`), the one resolving (`acaActive`), its step flow
//! (`DoV3ActionStep`, `NextV3ActionStep`), its targets (`CheckCardIsViableTargetV3`) and the
//! prompts it asks (`SetupPendingActionTargets`).
//!
//! The effect state sits beside the turn's [`crate::phase::Step`] rather than inside it: the step
//! says where the turn resumes once no effect is left, and the effects say who decides now.

mod actions;
#[cfg(test)]
mod by_text_tests;
mod costs;
mod deploy;
mod don;
mod don_pick;
pub(crate) mod history;
mod ko;
mod lasting;
mod nothing;
pub mod order;
mod passives;
mod procs;
mod prompts;
mod queue;
mod replace;
mod steps;
mod targets;
mod topdeck;
#[cfg(test)]
mod wave8a_fix1_tests;
#[cfg(test)]
mod wave8a_fix2_tests;
#[cfg(test)]
mod wave8a_fix3_tests;
#[cfg(test)]
mod wave8a_fix4_tests;
#[cfg(test)]
mod wave8a_tests;

pub use self::nothing::{EventNothing, EventWarning};
use optcg_cards::{CardIdx, v3};

use self::replace::Save;
use self::steps::Flow;
use crate::actions::DonSpot;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

/// `Action::Pick(ORDER_BASE + i)` picks the `i`-th entry of [`Game::action_choices`], as the
/// bridge's handles for the sim's action-choice cards (`Engine.ActionChoiceBase`).
pub const ORDER_BASE: Uid = 1_000_000;

/// The cards whose words say "until the end of your opponent's next **turn**" for a power, a cost, a
/// [Blocker] or a "can't be rested" they give. The data has one field for that and for "... next End Phase", so the cards
/// that say "turn" are named here (`tests/cards_wave3.rs` compares the list with their texts). Only
/// the words of a question use it: both wordings end a gift at the same moment (D036).
pub const GIFT_UNTIL_NEXT_TURN: &[&str] = &[
    "EB02-010", "EB02-060", "OP08-014", "OP08-095", "OP08-103", "OP09-013", "OP09-068", "OP09-084",
    "OP10-099", "OP11-119", "OP12-101", "OP13-026", "ST13-007", "ST13-010", "ST13-014", "ST22-012",
    "ST22-015",
    // Cost gifts and "cannot be rested" (wave 4). ST14-008 is not playable yet (its steps read
    // `AllyCostOrMore` as a detail), and the test that compares this list with the texts sees it.
    "EB02-011", "EB02-041", "OP08-088", "OP10-093", "OP11-034", "OP11-077", "OP13-120", "ST14-004",
    "ST14-008", "ST14-011", "ST14-016",
];

/// The sim's starting `iActionChoicesStack`.
const FIRST_STACK: u32 = 100;

/// An effect waiting to resolve (one entry of the sim's `acaPending`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PendingEffect {
    pub source: Uid,
    /// Index into the source card's V3 actions.
    pub action: u8,
    /// The player resolving it.
    pub seat: Seat,
    /// The sim's `iActionChoiceStack`: an effect may start only when no other waiting effect has a
    /// lower number, so effects that activate while another resolves wait for the older ones
    /// (CR 8-6-1-1).
    pub stack: u32,
    /// An effect that had already started and stepped aside for a replacement effect, to go on
    /// where it left off.
    pub resume: Option<Box<Suspended>>,
    /// Not an effect but the question whether to use the [Trigger] of `source`, a Life card that effect damage put in
    /// the hand (sim `QueueUpV3Trigger` 11523, `bIsTriggerChance`): it waits with the other effects by its number, and is
    /// asked of the owner once its turn comes (Zach's ruling of 2026-12-26). `action` is the card's first [Trigger].
    pub chance: bool,
}

/// A resolving effect set aside for a replacement effect (sim `V3ActionSwitchedToReplacementEffect`
/// 15961): it goes on at step `next`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Suspended {
    pub effect: ActiveEffect,
    pub next: usize,
}

/// The effect resolving now (the sim's `acaActive`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ActiveEffect {
    pub source: Uid,
    pub action: u8,
    pub seat: Seat,
    pub stack: u32,
    pub step: usize,
    /// The target slot being chosen (`iActionTargetIdx`).
    pub slot: usize,
    /// The cards chosen so far, per target slot of this step (`llTargetIDs`).
    pub picked: Vec<Vec<Uid>>,
    /// The DON!! chosen so far, per target slot, beside `picked`: both count toward the slot's
    /// number (a step may take "2 of your cards" from Characters and DON!! together).
    pub dons: Vec<Vec<DonSpot>>,
    /// The first slot's cards of the step before (`lPrevTargets`).
    pub prev: Vec<Uid>,
    /// How many DON!! the first slot of the step before chose: the sim keeps them in `lPrevTargets`
    /// beside the cards (17409), and a count needs no card.
    pub prev_dons: usize,
    /// Cards whose names `no_duplicate_names` still rules out (`lPrevNames`). A uid always holds
    /// its card wherever it moves, and a seat copy renames them with the rest, so a copy rules out
    /// the names of its own cards, never a hidden real one.
    pub prev_names: Vec<Uid>,
    /// The cards the effect is looking at (`lgo_TopDeck`), which stay in their own areas.
    pub shown: Vec<Uid>,
    /// The sim's `bOpponentReaction`: a `ForceOpponent` step handed the rest of the effect to the
    /// other player (`seat` is now theirs). Such a step with nothing left to choose and no Cancel
    /// asks nothing (`RemainingTargetsToSelect` 30726).
    pub forced: bool,
    /// Cards being put in order in a deck, waiting for the next pick (D003).
    pub arrange: Option<Arrange>,
    /// The question of a [`PendingEffect::chance`], asked now (`OfferTriggerOutOfOrder` 32863): nothing resolves.
    pub chance: bool,
}

/// Cards a player is putting in order in a deck: the look list going to the bottom or back on top
/// (`TopDeckToDeckBottom`, `TopDeckToDeckTop`), or Characters placed at the bottom of their owner's
/// deck together (CR 3-1-7). The owner of the cards decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Arrange {
    /// Not placed yet, in the order they go if the player keeps the rest as laid out.
    pub left: Vec<Uid>,
    pub placed: Vec<Uid>,
    pub kind: ArrangeKind,
    /// Where the effect goes on once every card is placed.
    pub resume: Flow,
}

/// What the cards being put in order are, and so when they move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArrangeKind {
    /// The look list (`shown`), still in its deck: a pick only reorders `shown`, and Finalize
    /// places the whole group, on top or at the bottom (D003).
    LookList { to_top: bool },
    /// Characters already at the bottom of their owner's deck, together: a pick moves the card
    /// just above the ones left.
    InPlace,
}

impl Arrange {
    /// Each card of the group goes to the bottom of its deck.
    pub(crate) fn to_bottom(&self) -> bool {
        self.kind == ArrangeKind::LookList { to_top: false }
    }
}

/// An action a card queued "at the end of this turn" (sim `tEndOfTurnActions`, kept on the Leader of
/// `seat`, the player whose effect queued it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EndOfTurn {
    pub seat: Seat,
    pub source: Uid,
    pub action: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Effects {
    pub pending: Vec<PendingEffect>,
    pub active: Option<ActiveEffect>,
    /// The next stack number to stamp (`iActionChoicesStack`).
    pub stack: u32,
    /// Moves off the field waiting for replacement effects (the sim's `lgo_SaveQueue`).
    pub saves: Vec<Save>,
    /// Characters an effect K.O.'d that no replacement effect covers, K.O.'d for good once their
    /// step is done and no K.O. replacement waits (the sim's `lgo_KOQueue`, which waits for the effect's end).
    pub ko_queue: Vec<Save>,
    /// The Characters the last effect to K.O. at its own steps has K.O.'d there, oldest first, each
    /// with the DON!! given to it that went back ([`Game::effect_kos`]).
    pub kod: Vec<(Save, u8)>,
    /// Set on a copy by [`Game::end_effect_after`]: the resolving effect ends when it would enter a
    /// step numbered this or more.
    pub stop_after: Option<usize>,
    /// The actions queued for the end of the turn, in the order queued.
    pub end_of_turn: Vec<EndOfTurn>,
    /// [Trigger] cards used against effect damage, whose [Trigger] resolves with the card in no area; each is trashed
    /// once its own effect no longer waits, before the dealing effect goes on (CR 10-1-5-3).
    pub loose_triggers: Vec<Uid>,
}

impl Effects {
    pub(crate) fn new() -> Effects {
        Effects {
            pending: Vec::new(),
            active: None,
            stack: FIRST_STACK,
            saves: Vec::new(),
            ko_queue: Vec::new(),
            kod: Vec::new(),
            stop_after: None,
            end_of_turn: Vec::new(),
            loose_triggers: Vec::new(),
        }
    }

    /// Renames every card these effects name, by place, for [`Game::relabel`].
    pub(crate) fn map_uids(&mut self, f: impl Fn(Uid) -> Uid) {
        let Effects {
            pending,
            active,
            stack: _,
            saves,
            ko_queue,
            kod,
            stop_after: _,
            end_of_turn,
            loose_triggers,
        } = self;
        for p in pending.iter_mut() {
            let PendingEffect {
                source,
                action: _,
                seat: _,
                stack: _,
                resume,
                chance: _,
            } = p;
            *source = f(*source);
            if let Some(s) = resume {
                let Suspended { effect, next: _ } = &mut **s;
                effect.map_uids(&f);
            }
        }
        if let Some(a) = active {
            a.map_uids(&f);
        }
        for s in saves {
            let Save {
                card,
                removal: _,
                remover: _,
                source,
                action: _,
                step: _,
                face_up: _,
                shown: _,
            } = s;
            *source = f(*source);
            *card = f(*card);
        }
        for s in ko_queue.iter_mut().chain(kod.iter_mut().map(|(s, _)| s)) {
            s.card = f(s.card);
            s.source = f(s.source);
        }
        for uid in loose_triggers.iter_mut() {
            *uid = f(*uid);
        }
        for e in end_of_turn {
            let EndOfTurn { seat: _, source, action: _ } = e;
            *source = f(*source);
        }
    }
}

impl ActiveEffect {
    fn map_uids(&mut self, f: &impl Fn(Uid) -> Uid) {
        let ActiveEffect {
            source,
            action: _,
            seat: _,
            stack: _,
            step: _,
            slot: _,
            picked,
            dons,
            prev,
            prev_dons: _,
            prev_names,
            shown,
            forced: _,
            arrange,
            chance: _,
        } = self;
        *source = f(*source);
        for uid in picked
            .iter_mut()
            .flatten()
            .chain(prev)
            .chain(prev_names)
            .chain(shown)
        {
            *uid = f(*uid);
        }
        for spot in dons.iter_mut().flatten() {
            if let DonSpot::Given(uid) = spot {
                *uid = f(*uid);
            }
        }
        if let Some(Arrange {
            left,
            placed,
            kind: _,
            resume: _,
        }) = arrange
        {
            for uid in left.iter_mut().chain(placed) {
                *uid = f(*uid);
            }
        }
    }
}

/// A put-back of the look list in progress, as the sim's table records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PutBackTable {
    pub placed: usize,
    pub to_top: bool,
}

/// The Characters the last effect to K.O. at its own steps K.O.'d there ([`Game::effect_kos`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectKos {
    /// The effect: its card and ability.
    pub card: Uid,
    pub action: u8,
    /// Each Character, oldest first, with the DON!! given to it that went back.
    pub cards: Vec<(Uid, u8)>,
}

/// The effect resolving now, as the sim's table records it (`StateWriter.Effect`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectState {
    pub card: Uid,
    pub action: u8,
    pub step: u8,
    pub seat: Seat,
    /// This step's chosen cards, then the previous step's, then the Characters waiting for a
    /// replacement to save them, each once.
    pub targets: Vec<Uid>,
    /// The [Trigger] question of effect damage about `card`, which the sim's table writes with no card and the card as
    /// its target.
    pub question: bool,
}

/// The first question of an effect the game raised, which may be answered with no: [`Game::optional_use`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionalUse {
    /// The card whose effect it is.
    pub source: Uid,
    pub card: CardIdx,
    /// Index into the card's V3 actions.
    pub action: u8,
    /// How many leading steps are marked `required`: what the effect makes the player pay before
    /// anything else.
    pub cost_steps: usize,
}

/// A card choice an effect step asks, as its card's data says it: [`Game::effect_step`].
#[derive(Clone, Debug, PartialEq)]
pub struct EffectStep {
    /// What the step does to the cards chosen.
    pub effect: v3::Effect,
    /// Where they are chosen from, how many, and which ones may be.
    pub target: v3::Target,
    /// The step's other descriptions of the cards it may take (`targetOverrides`).
    pub target_overrides: Vec<v3::Target>,
    /// No "Done choosing": the player chooses until the count is met.
    pub exact: bool,
    /// The card to play is chosen and the Character area is full, so one of the player's
    /// Characters is chosen now, to be trashed to make room (CR 3-7-6-1).
    pub make_room: bool,
    /// The step's place in its effect, from 1, and how many steps the effect has.
    pub number: usize,
    pub steps: usize,
    /// How many cards and DON!! the player has chosen for this step so far, and how many more it
    /// takes now (`remaining`: its count less the picks, cut to what can be picked).
    pub picked: usize,
    pub left: usize,
    /// The DON!! chosen for this step that the table doesn't show yet: an effect that rests, sets
    /// active or holds them does it when the step ends. A price in DON!! returns each at once,
    /// so it has none.
    pub chosen_dons: Vec<DonSpot>,
    /// The cards chosen for this step so far, which the step applies when it ends. What a player
    /// may be told of them is for the caller to cut: a hidden card is named here too.
    pub chosen_cards: Vec<Uid>,
    /// The card says "until the end of your opponent's next turn" for the gift this step gives
    /// (`GIFT_UNTIL_NEXT_TURN`), where any other says "End Phase".
    pub next_turn: bool,
}

impl Game {
    pub fn effect(&self) -> Option<EffectState> {
        let a = self.effects.active.as_ref()?;
        let mut targets: Vec<Uid> = Vec::new();
        for uid in a.picked.iter().flatten().chain(&a.prev).copied().chain(self.save_queue()) {
            if !targets.contains(&uid) {
                targets.push(uid);
            }
        }
        Some(EffectState {
            question: a.chance,
            card: a.source,
            action: a.action,
            step: a.step as u8,
            seat: a.seat,
            targets,
        })
    }

    /// The Life card whose [Trigger] its owner is being asked about, still in Life (CR 10-1-5-1).
    pub fn trigger_question(&self) -> Option<Uid> {
        match self.step {
            crate::phase::Step::LifeTrigger { card, .. } => Some(card),
            _ => None,
        }
    }

    /// The card whose [Trigger] its owner is being asked about after effect damage put it in the hand (the sim's
    /// out-of-order question, `OfferTriggerOutOfOrder` 32863).
    pub fn trigger_chance(&self) -> Option<Uid> {
        self.effects.active.as_ref().filter(|a| a.chance).map(|a| a.source)
    }

    /// Whether `card` is a [Trigger] its owner used from the hand after effect damage, not yet trashed.
    pub fn used_from_the_hand(&self, card: Uid) -> bool {
        self.effects.loose_triggers.contains(&card)
    }

    /// Whether `card` is a [Trigger] used from the hand after effect damage whose effect still runs: the active effect, or
    /// waiting (queued, or stepped aside for a replacement). Once neither holds, the card is trashed
    /// (`trash_finished_loose_triggers`, which runs with no effect active).
    pub fn hand_trigger_runs(&self, card: Uid) -> bool {
        self.used_from_the_hand(card)
            && (self.effects.active.as_ref().is_some_and(|a| a.source == card)
                || self.effects.pending.iter().any(|p| p.source == card))
    }

    /// The [Trigger] card whose effect is being used, which is in no area until it ends
    /// (CR 10-1-5-3), whatever effect is asking now.
    pub fn resolving_trigger(&self) -> Option<Uid> {
        match self.step {
            crate::phase::Step::TriggerResolving { card, .. }
                if self.zone_of_opt(card).is_none() =>
            {
                Some(card)
            }
            _ => self.effects.loose_triggers.iter().copied().find(|&card| self.zone_of_opt(card).is_none()),
        }
    }

    /// The cards the resolving effect is looking at (the sim's `shown`).
    pub fn shown(&self) -> &[Uid] {
        self.effects
            .active
            .as_ref()
            .map_or(&[], |a| a.shown.as_slice())
    }

    /// The seat looking at the cards of the look list, which knows each one and where it lies. The
    /// other seat is looking at nothing.
    pub fn looker(&self) -> Option<Seat> {
        let a = self.effects.active.as_ref()?;
        match self.look_arrangement() {
            Some(arrange) => self.arrange_owner(arrange),
            None => (!a.shown.is_empty()).then_some(a.seat),
        }
    }

    /// [`Game::shown`], keeping the cards `seat` knows are in it. The seat looking knows every
    /// one. Any other seat knows a card only when it knows which card it is and where it lies: a
    /// card revealed to both, or a card of the trash. A card whose name it knows but not its place
    /// (a card placed at the bottom of a deck among others, CR 3-1-8) would show that the card is
    /// among those looked at. While the look list is put back, the looking seat sees the cards left
    /// as laid out, and the other seat sees them in deck order.
    pub fn shown_to(&self, seat: Seat) -> Vec<Uid> {
        let mut shown = self.shown().to_vec();
        if let Some(arrange) = self.look_arrangement() {
            if self.arranger() == Some(seat) {
                // Only the cards still to arrange.
                shown.drain(..arrange.placed.len());
            } else {
                // Not the order the owner has laid out, which the other seat must not learn.
                self.sort_in_deck(&mut shown);
            }
        }
        let looking = self.looker() == Some(seat);
        shown.retain(|&uid| {
            let known = self.card(uid).known[seat.index()];
            known.identity && (looking || known.position)
        });
        shown
    }

    /// With `on`, the steps of effects that act are kept for [`Game::take_acted`].
    pub fn set_track_acts(&mut self, on: bool) {
        self.track_acts = on;
        self.acted.clear();
    }

    /// The steps that acted since the last call, once each, while [`Game::set_track_acts`] is on.
    /// For the replay test only: it is no part of the game, so nothing a seat sees and nothing in
    /// a saved game depends on it.
    pub fn take_acted(&mut self) -> Vec<crate::state::ActedStep> {
        std::mem::take(&mut self.acted)
    }

    /// With `on`, a put-back of the look list waits for Finalize once one card is left, as the
    /// sim does, so that the table matches the sim's at that decision too.
    ///
    /// Off by default, and the board relies on that: `next_placement` in `optcg_play`'s session
    /// assumes the engine places the last card itself. A game built by `import_table` or
    /// `from_table` starts with it off. The replay turns it on, and a follower of the sim must turn
    /// it on after each import.
    pub fn set_wait_for_finalize(&mut self, on: bool) {
        self.wait_for_finalize = on;
        self.decision = self.decide();
    }

    /// A seat copy for `seat` while another seat puts the look list back: the order picked is that
    /// seat's secret, so the copy has nothing placed and the cards in deck order.
    pub(crate) fn forget_picks(&mut self, seat: Seat) {
        let Some(arrange) = self.look_arrangement() else {
            return;
        };
        if self.arranger() == Some(seat) {
            return;
        }
        let mut group: Vec<Uid> = arrange
            .placed
            .iter()
            .chain(&arrange.left)
            .copied()
            .collect();
        self.sort_in_deck(&mut group);
        let e = self.active_mut();
        e.shown = group.clone();
        let arr = e.arrange.as_mut().expect("an arrangement waits");
        arr.left = group;
        arr.placed.clear();
        self.decision = self.decide();
    }

    /// The put-back that is arranging the look list now, if one is.
    pub(crate) fn look_arrangement(&self) -> Option<&Arrange> {
        self.effects
            .active
            .as_ref()?
            .arrange
            .as_ref()
            .filter(|r| matches!(r.kind, ArrangeKind::LookList { .. }))
    }

    /// The seat that owns the cards being put in order, who decides their order.
    fn arranger(&self) -> Option<Seat> {
        self.arrange_owner(self.effects.active.as_ref()?.arrange.as_ref()?)
    }

    fn arrange_owner(&self, arrange: &Arrange) -> Option<Seat> {
        let &first = arrange.left.first().or(arrange.placed.first())?;
        Some(self.card(first).owner)
    }

    /// `cards` in the order they sit in their deck, top first.
    pub(crate) fn sort_in_deck(&self, cards: &mut [Uid]) {
        let Some(&first) = cards.first() else { return };
        let deck = self.zone_uids(self.card(first).owner, ZoneKind::Deck);
        cards.sort_by_key(|u| deck.iter().position(|d| d == u));
    }

    /// While the look list is being put back: how many cards are placed and whether the group goes
    /// on top (`placed` and `to_top` of the sim's table). The order picked is the owner's secret,
    /// so a seat copy for the other seat shows none placed.
    pub fn put_back_table(&self) -> Option<PutBackTable> {
        let arrange = self.look_arrangement()?;
        Some(PutBackTable {
            placed: arrange.placed.len(),
            to_top: arrange.kind == (ArrangeKind::LookList { to_top: true }),
        })
    }

    /// The card whose effect is resolving, when `seat` knows which card it is.
    pub fn resolving_for(&self, seat: Seat) -> Option<Uid> {
        let source = self.effects.active.as_ref()?.source;
        self.card(source).known[seat.index()]
            .identity
            .then_some(source)
    }

    /// The cards `seat` is putting in order in a deck, in the order they go if kept as laid out,
    /// and whether each one placed goes to the bottom. `Some` only while `seat` decides that.
    pub fn arranging(&self, seat: Seat) -> Option<(Vec<Uid>, bool)> {
        let arrange = self.effects.active.as_ref()?.arrange.as_ref()?;
        (self.outcome().is_none() && self.arranger() == Some(seat))
            .then(|| (arrange.left.clone(), arrange.to_bottom()))
    }

    /// The card choice the resolving effect asks of `seat`, from its card's printed data. `Some`
    /// only while `seat` decides that choice and knows which card the effect is.
    pub fn effect_step(&self, seat: Seat) -> Option<EffectStep> {
        let a = self.effects.active.as_ref()?;
        if self.outcome().is_some()
            || self.decision.actor != seat
            || !self.card(a.source).known[seat.index()].identity
        {
            return None;
        }
        let Some(prompts::Prompt::Targets { select, .. }) = self.prompt(a) else {
            return None;
        };
        let step = self.step_of(a);
        let make_room = self.needs_self_deploy_swap(&step, a)
            || self.needs_deploy_swap(&step, a) && a.picked[a.slot].len() == 1;
        Some(EffectStep {
            target: step.targets.get(a.slot).cloned().or_else(|| make_room.then(Default::default))?,
            target_overrides: step.target_overrides.clone(),
            make_room,
            exact: select.is_none(),
            number: a.step + 1,
            steps: self.action_of(a.source, a.action).steps.len(),
            picked: Self::picked_n(a),
            left: self.remaining(&step, a),
            chosen_cards: a.picked.get(a.slot).cloned().unwrap_or_default(),
            // A "DON!! -N" and a "return 1 or more" give the DON!! back at once: the table shows them gone, and a mark
            // would cover the DON!! of that kind that are left.
            chosen_dons: if step.effect.don_minus > 0 || step.effect.optional_return_don {
                Vec::new()
            } else {
                a.dons.get(a.slot).cloned().unwrap_or_default()
            },
            next_turn: GIFT_UNTIL_NEXT_TURN.contains(&self.db.def(self.card(a.source).card).id.as_str()),
            effect: step.effect,
        })
    }

    /// The cards whose effects are resolving or waiting, which a seat copy keeps in their places.
    pub(crate) fn effect_sources(&self) -> Vec<Uid> {
        let mut out: Vec<Uid> = self.effects.active.iter().map(|a| a.source).collect();
        for p in &self.effects.pending {
            out.push(p.source);
            if let Some(s) = &p.resume {
                out.push(s.effect.source);
            }
        }
        out.extend(self.effects.saves.iter().map(|s| s.source));
        out.extend(self.effects.ko_queue.iter().map(|s| s.source));
        out.extend(self.effects.end_of_turn.iter().map(|e| e.source));
        out.extend(self.effects.loose_triggers.iter().copied());
        out
    }

    /// After a seat copy dealt another card with a [Trigger] into the place of a question's card: each question names
    /// that card's first [Trigger].
    pub(crate) fn renumber_chances(&mut self) {
        let first = |g: &Game, card: Uid| {
            g.db.def(g.card(card).card).actions.iter().position(|a| a.proc.trigger).map(|i| i as u8)
        };
        for i in 0..self.effects.pending.len() {
            let p = &self.effects.pending[i];
            if let Some(n) = p.chance.then(|| first(self, p.source)).flatten() {
                self.effects.pending[i].action = n;
            }
        }
        if let Some(n) = self.effects.active.as_ref().filter(|a| a.chance).and_then(|a| first(self, a.source)) {
            self.effects.active.as_mut().expect("asked").action = n;
        }
        self.decision = self.decide();
    }

    /// The cards in the hand whose [Trigger] question waits or is asked after effect damage.
    pub(crate) fn chance_cards(&self) -> Vec<Uid> {
        let pending = self.effects.pending.iter().filter(|p| p.chance).map(|p| p.source);
        let active = self.effects.active.iter().filter(|a| a.chance).map(|a| a.source);
        pending.chain(active).collect()
    }

    pub(crate) fn action_of(&self, source: Uid, action: u8) -> &v3::Action {
        &self.db.def(self.card(source).card).actions[usize::from(action)]
    }
}
