//! Card effects as the sim runs its V3 effect data (1.45a `GameplayLogicScript.cs`): the effects
//! waiting to resolve (`acaPending`), the one resolving (`acaActive`), its step flow
//! (`DoV3ActionStep`, `NextV3ActionStep`), its targets (`CheckCardIsViableTargetV3`) and the
//! prompts it asks (`SetupPendingActionTargets`).
//!
//! The effect state sits beside the turn's [`crate::phase::Step`] rather than inside it: the step
//! says where the turn resumes once no effect is left, and the effects say who decides now.

mod actions;
mod costs;
mod deploy;
pub(crate) mod history;
pub mod order;
mod passives;
mod procs;
mod prompts;
mod queue;
mod replace;
mod steps;
mod targets;
mod topdeck;

use optcg_cards::v3;

use self::replace::Save;
use self::steps::Flow;
use crate::ids::{Seat, Uid, ZoneKind};
use crate::state::Game;

/// `Action::Pick(ORDER_BASE + i)` picks the `i`-th entry of [`Game::action_choices`], as the
/// bridge's handles for the sim's action-choice cards (`Engine.ActionChoiceBase`).
pub const ORDER_BASE: Uid = 1_000_000;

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
    /// The first slot's cards of the step before (`lPrevTargets`).
    pub prev: Vec<Uid>,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Effects {
    pub pending: Vec<PendingEffect>,
    pub active: Option<ActiveEffect>,
    /// The next stack number to stamp (`iActionChoicesStack`).
    pub stack: u32,
    /// Moves off the field waiting for replacement effects (the sim's `lgo_SaveQueue`).
    pub saves: Vec<Save>,
}

impl Effects {
    pub(crate) fn new() -> Effects {
        Effects {
            pending: Vec::new(),
            active: None,
            stack: FIRST_STACK,
            saves: Vec::new(),
        }
    }

    /// Renames every card these effects name, by place, for [`Game::relabel`].
    pub(crate) fn map_uids(&mut self, f: impl Fn(Uid) -> Uid) {
        let Effects {
            pending,
            active,
            stack: _,
            saves,
        } = self;
        for p in pending.iter_mut() {
            let PendingEffect {
                source,
                action: _,
                seat: _,
                stack: _,
                resume,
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
            } = s;
            *source = f(*source);
            *card = f(*card);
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
            prev,
            prev_names,
            shown,
            forced: _,
            arrange,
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
}

/// A card choice an effect step asks, as its card's data says it: [`Game::effect_step`].
#[derive(Clone, Debug, PartialEq)]
pub struct EffectStep {
    /// What the step does to the cards chosen.
    pub effect: v3::Effect,
    /// Where they are chosen from, how many, and which ones may be.
    pub target: v3::Target,
    /// No "Done choosing": the player chooses until the count is met.
    pub exact: bool,
    /// The card to play is chosen and the Character area is full, so one of the player's
    /// Characters is chosen now, to be trashed to make room (CR 3-7-6-1).
    pub make_room: bool,
    /// The step's place in its effect, from 1, and how many steps the effect has.
    pub number: usize,
    pub steps: usize,
}

impl Game {
    pub fn effect(&self) -> Option<EffectState> {
        let a = self.effects.active.as_ref()?;
        let mut targets: Vec<Uid> = Vec::new();
        let saved = self.effects.saves.iter().map(|s| &s.card);
        for &uid in a.picked.iter().flatten().chain(&a.prev).chain(saved) {
            if !targets.contains(&uid) {
                targets.push(uid);
            }
        }
        Some(EffectState {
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

    /// The [Trigger] card whose effect is being used, which is in no area until it ends
    /// (CR 10-1-5-3), whatever effect is asking now.
    pub fn resolving_trigger(&self) -> Option<Uid> {
        match self.step {
            crate::phase::Step::TriggerResolving { card, .. }
                if self.zone_of_opt(card).is_none() =>
            {
                Some(card)
            }
            _ => None,
        }
    }

    /// The cards the resolving effect is looking at (the sim's `shown`).
    pub fn shown(&self) -> &[Uid] {
        self.effects
            .active
            .as_ref()
            .map_or(&[], |a| a.shown.as_slice())
    }

    /// [`Game::shown`], keeping only the cards whose identity `seat` knows. While the look list is
    /// put back, the looking seat sees the cards left as laid out, and the other seat sees them in
    /// deck order. The player looking knows every card they look at; a card revealed to both is
    /// known to both.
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
        shown.retain(|&uid| self.card(uid).known[seat.index()].identity);
        shown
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
        Some(EffectStep {
            target: step.targets.get(a.slot)?.clone(),
            make_room: self.needs_deploy_swap(&step, a) && a.picked[a.slot].len() == 1,
            exact: select.is_none(),
            number: a.step + 1,
            steps: self.action_of(a.source, a.action).steps.len(),
            effect: step.effect,
        })
    }

    pub(crate) fn action_of(&self, source: Uid, action: u8) -> &v3::Action {
        &self.db.def(self.card(source).card).actions[usize::from(action)]
    }
}
