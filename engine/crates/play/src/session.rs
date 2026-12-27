//! A test game: Zach's moves, the bot's moves, the log and the flags, saved after every move.
//!
//! The session is the only holder of the `Game`. Its public calls answer from Zach's seat: the
//! bot's options, labels and hidden cards stay inside, and the bot's pick reaches the log only
//! as a `BotChoice` line.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use optcg_cards::{CardDb, CardDef, CardIdx, DeckError, Unsupported};
use optcg_core::bot::{RandomBot, first_player};
use optcg_core::effects::{ORDER_BASE, OptionalUse};
use optcg_core::save::{ReplayError, SavedGame};
use optcg_core::{
    Action, ButtonKind, EndReason, Event, Game, Illegal, Outcome, Phase, Seat, Uid, ZoneKind,
};

use crate::board::{Board, build_board};
use crate::decks::{DeckFile, Refusal, vet};
use crate::detail::{CardDetail, card_detail};
use crate::log::{LogKind, LogLine, event_text};
use crate::options::{OptionView, my_options};
use crate::popup::bot_window;
use crate::playtest::{FORMAT, Flag, Playtest};
use crate::repeat::{is_cancel, is_order, order_skips, pointless};
use crate::step::{self, many_picks, step_key};
use crate::warning::{EventWarned, event_words};
use crate::whynot::why_not_lines;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    Me,
    Bot,
    CoinFlip,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameSetup {
    pub mine: DeckFile,
    pub bots: DeckFile,
    pub me: Seat,
    pub first: First,
    pub seed: u64,
}

/// Who the game is waiting for. `Over` carries the result line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Waiting {
    Me,
    Bot,
    Over(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChooseError {
    NotMyDecision,
    /// The click was made for decision `got`, and the game is at `now`.
    Stale {
        now: u64,
        got: u64,
    },
    NoSuchOption(usize),
    Illegal(Illegal),
    /// The order isn't exactly the cards being put back, or nothing is being put back.
    WrongOrder,
    /// The card can't be given DON!! now, or not that many.
    CantGiveDon,
    /// The card can't attack now, or not that target.
    CantAttack,
    /// The cards sent for a step that picks several (ruling R39) aren't a set it takes.
    Picks(PickError),
    /// This session shows a replay: nothing can be played in it.
    ReadOnly,
}

/// Why `Session::choose_many` refused its cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickError {
    /// My decision isn't a step that picks several cards.
    NoStep,
    Empty,
    /// A card is sent twice.
    Repeated,
    /// A card isn't one of the step's picks, or the step stops offering it after the picks
    /// before it.
    NotOffered,
    TooMany,
    /// Fewer than a step that picks exactly its count takes.
    TooFew,
}

impl fmt::Display for ChooseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChooseError::NotMyDecision => write!(f, "It is not your decision."),
            ChooseError::Stale { .. } => write!(f, "That choice was for an earlier decision."),
            ChooseError::NoSuchOption(i) => write!(f, "There is no option {i}."),
            ChooseError::Illegal(why) => write!(f, "The game refused it: {why}"),
            ChooseError::WrongOrder => write!(f, "That order isn't the cards being put back."),
            ChooseError::CantGiveDon => write!(f, "That card can't be given that many DON!!."),
            ChooseError::CantAttack => write!(f, "That card can't attack that card now."),
            ChooseError::Picks(why) => write!(f, "Those cards can't be picked together: {why:?}."),
            ChooseError::ReadOnly => write!(f, "This is a replay, so nothing can be played in it."),
        }
    }
}

impl std::error::Error for ChooseError {}

#[derive(Debug)]
pub enum StartError {
    Deck { name: String, error: DeckError },
    Unsupported { name: String, refused: Unsupported },
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartError::Deck { name, error } => write!(f, "Deck {name}: {error}"),
            StartError::Unsupported { name, refused } => {
                write!(f, "Deck {name} has cards the engine can't play:\n{refused}")
            }
        }
    }
}

impl std::error::Error for StartError {}

#[derive(Debug)]
pub enum ResumeError {
    Replay(ReplayError),
    /// The bot, given the same view, would pick another option than the file records at `step`.
    BotDisagrees {
        step: usize,
    },
}

impl fmt::Display for ResumeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResumeError::Replay(e) => write!(f, "{e}"),
            ResumeError::BotDisagrees { step } => write!(
                f,
                "the AI would choose differently at move {step}, so this game can't continue as saved"
            ),
        }
    }
}

impl std::error::Error for ResumeError {}

/// Why the board plays a decision of mine at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtOnce {
    /// A card choice whose one option is "Done choosing" (ruling R28).
    NothingToChoose,
    /// A block whose one option is "Don't block": none of my Characters can block (ruling R37).
    NoBlocker,
    /// The first question of an effect I used this turn, which would do nothing but cost me again:
    /// the board answers "no" (ruling R73).
    Repeat(OptionalUse),
    /// My waiting effects ask in which order they go, and every one of them would be skipped at
    /// its own question: the board takes the first, the effect of this card (ruling R73).
    Order(Uid),
}

/// Who made a move, for the log line in front of it.
#[derive(Clone, Copy, PartialEq)]
enum Mover {
    Me,
    MeOnly,
    Bot,
}

pub struct Session {
    game: Game,
    me: Seat,
    bot: RandomBot,
    /// The file as it would be saved now: choices, flags, log texts and result stay current.
    playtest: Playtest,
    log: Vec<LogLine>,
    /// Set for a session a replay shows: it answers, and plays nothing.
    read_only: bool,
    /// The effects the game raised that I answered with anything but no, with the turn: the same
    /// effect of a card with the same number counts as used (ruling R73). Played again from the
    /// moves, so a file needs none of it.
    used: Vec<Used>,
    /// The effects I asked to be asked about once more this turn. Never saved.
    again: Vec<Used>,
    /// What the board's trial found at the decision with this serial: the effects it would skip
    /// (their keys), or none. It doesn't depend on Ask me again, which is read after it.
    trial: Mutex<Option<(u64, Option<Vec<Key>>)>>,
    /// The card of mine being played into a full area, while a Character must make room for it.
    deploying: Option<Uid>,
}

/// An effect of a card: the turn, the card's number without its art, and the index of the action.
type Used = (u32, String, u8);

/// An effect of a card without the turn: the card's number and the index of the action.
type Key = (String, u8);

/// Why a move of a file stopped `play_choices`.
pub(crate) enum MoveFault {
    /// The bot, given the same view, would pick another option.
    BotDisagrees,
    /// The choice isn't one of the decision's `options`, or the game refused it.
    Refused {
        options: usize,
        refused: Option<String>,
    },
}

/// The option that takes nothing and ends `me`'s card choice: its first button that isn't
/// Cancel ("Done choosing"). `None` when `me` isn't deciding, or the step has no such button.
pub(crate) fn done_option(game: &Game, me: Seat) -> Option<usize> {
    let decision = game.decision();
    (decision.actor == me)
        .then(|| {
            decision.options.iter().position(
                |a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel),
            )
        })
        .flatten()
}

fn bot_for(seed: u64, me: Seat) -> RandomBot {
    let [p0, p1] = RandomBot::pair(seed);
    match me.other() {
        Seat::P0 => p0,
        Seat::P1 => p1,
    }
}

impl Session {
    pub fn start(
        db: Arc<CardDb>,
        setup: &GameSetup,
        started_unix: u64,
    ) -> Result<Session, StartError> {
        let mut texts = Vec::new();
        for file in [&setup.mine, &setup.bots] {
            texts.push(vet(&file.text, &db).map_err(|refusal| match refusal {
                Refusal::Unreadable(error) => StartError::Deck {
                    name: file.name.clone(),
                    error,
                },
                Refusal::Cards { refused, .. } => StartError::Unsupported {
                    name: file.name.clone(),
                    refused,
                },
            })?);
        }
        let [mine, bots] = <[String; 2]>::try_from(texts).expect("two decks");
        let me = setup.me;
        let first = match setup.first {
            First::Me => me,
            First::Bot => me.other(),
            First::CoinFlip => first_player(setup.seed),
        };
        let mut decks = [String::new(), String::new()];
        decks[me.index()] = mine;
        decks[me.other().index()] = bots;
        let saved = SavedGame::new(&db, decks, first, setup.seed);
        let game = saved
            .replay(Arc::clone(&db))
            .expect("both decks passed the playability check");
        Ok(Session {
            game,
            me,
            bot: bot_for(setup.seed, me),
            playtest: Playtest {
                format: FORMAT,
                saved,
                me,
                deck_names: [setup.mine.name.clone(), setup.bots.name.clone()],
                started_unix,
                flags: Vec::new(),
                log: Vec::new(),
                opens: Vec::new(),
                result: None,
                copied_from: None,
            },
            log: Vec::new(),
            read_only: false,
            used: Vec::new(),
            again: Vec::new(),
            trial: Mutex::new(None),
            deploying: None,
        })
    }

    /// Plays the file's moves again from the deal, the bot's seat deciding by its own stream, so
    /// that the bot goes on choosing exactly as it would have. Refuses a file the bot wouldn't
    /// have played.
    pub fn resume(db: Arc<CardDb>, playtest: Playtest) -> Result<Session, ResumeError> {
        let Playtest {
            format,
            mut saved,
            me,
            deck_names,
            started_unix,
            flags,
            log: saved_log,
            opens: _,
            result,
            copied_from,
        } = playtest;
        saved.replay(Arc::clone(&db)).map_err(ResumeError::Replay)?;
        let choices = std::mem::take(&mut saved.choices);
        let mut session = Session::dealt(db, format, saved, me, deck_names, started_unix)
            .map_err(ResumeError::Replay)?;
        session
            .play_choices(&choices, |_, _| true)
            .map_err(|(step, fault)| match fault {
                MoveFault::BotDisagrees => ResumeError::BotDisagrees { step },
                MoveFault::Refused { options, refused } => {
                    ResumeError::Replay(ReplayError::BadChoice {
                        step,
                        choice: choices[step],
                        options,
                        refused,
                    })
                }
            })?;
        session.settle(result.is_some(), &saved_log, flags);
        session.playtest.copied_from = copied_from;
        Ok(session)
    }

    /// The game of `saved` as dealt: `saved` has no choices yet, and nothing is logged.
    pub(crate) fn dealt(
        db: Arc<CardDb>,
        format: u32,
        saved: SavedGame,
        me: Seat,
        deck_names: [String; 2],
        started_unix: u64,
    ) -> Result<Session, ReplayError> {
        let game = saved.replay(db)?;
        Ok(Session {
            game,
            me,
            bot: bot_for(saved.seed, me),
            playtest: Playtest {
                format,
                saved,
                me,
                deck_names,
                started_unix,
                flags: Vec::new(),
                log: Vec::new(),
                opens: Vec::new(),
                result: None,
                copied_from: None,
            },
            log: Vec::new(),
            read_only: false,
            used: Vec::new(),
            again: Vec::new(),
            trial: Mutex::new(None),
            deploying: None,
        })
    }

    /// Plays `choices` one at a time, the bot's seat deciding by its own stream (which each of
    /// its moves advances), and stops at the first that the bot wouldn't pick, that isn't one of
    /// the decision's options or that the game refuses: that move is not played, and its step
    /// comes back with why. `after` runs once each move is played, with its step, and says
    /// whether to go on. This is the one loop that plays a file's moves: resuming a game and
    /// opening a replay both go through it.
    pub(crate) fn play_choices(
        &mut self,
        choices: &[u32],
        mut after: impl FnMut(&Session, usize) -> bool,
    ) -> Result<(), (usize, MoveFault)> {
        for (step, &choice) in choices.iter().enumerate() {
            let index = choice as usize;
            let mover = if self.deciding() == Some(self.me.other()) {
                if self.bot_pick() != index {
                    return Err((step, MoveFault::BotDisagrees));
                }
                Mover::Bot
            } else {
                Mover::Me
            };
            let options = if self.deciding().is_some() {
                self.game.decision().options.len()
            } else {
                0
            };
            let refuse = |refused| (step, MoveFault::Refused { options, refused });
            if index >= options {
                return Err(refuse(None));
            }
            self.apply_move(index, mover)
                .map_err(|e| refuse(Some(e.to_string())))?;
            if !after(self, step) {
                break;
            }
        }
        Ok(())
    }

    /// Ends a session built from a file's moves: concedes when the file did, takes the file's
    /// log lines (with their kinds and keys) and its flags.
    pub(crate) fn settle(&mut self, conceded: bool, saved_log: &[String], flags: Vec<Flag>) {
        if conceded {
            self.concede();
        }
        self.log = restore_log(std::mem::take(&mut self.log), saved_log);
        self.playtest.log = self.log.iter().map(|l| l.text.clone()).collect();
        self.playtest.opens = (0..self.log.len()).filter(|&i| self.log[i].opens).collect();
        self.playtest.flags = flags;
    }

    /// Makes this the session of a replay: from now on it plays nothing and writes nothing.
    pub(crate) fn make_read_only(&mut self) {
        self.read_only = true;
    }

    pub fn read_only(&self) -> bool {
        self.read_only
    }

    pub fn me(&self) -> Seat {
        self.me
    }

    /// The moves applied so far, Zach's and the bot's: the position in the file's choices.
    pub fn serial(&self) -> u64 {
        self.playtest.saved.choices.len() as u64
    }

    fn deciding(&self) -> Option<Seat> {
        self.game
            .outcome()
            .is_none()
            .then(|| self.game.decision().actor)
    }

    pub fn waiting(&self) -> Waiting {
        match self.deciding() {
            Some(seat) if seat == self.me => Waiting::Me,
            Some(_) => Waiting::Bot,
            None => Waiting::Over(ai_words(self.playtest.result.as_deref().unwrap_or_default())),
        }
    }

    /// My buttons. Empty unless I decide.
    pub fn options(&self) -> Vec<OptionView> {
        if self.read_only {
            return Vec::new();
        }
        my_options(&self.game, self.me)
    }

    /// The warning for option `index` of decision `serial`, when it plays an Event of mine whose effect would do
    /// nothing now (`Game::event_warning`). `printed` gives a card's printed words, for the warning's own.
    pub fn event_warning(&self, serial: u64, index: usize, printed: &dyn Fn(&CardDef) -> Option<String>) -> Option<EventWarned> {
        if self.read_only || self.deciding() != Some(self.me) || serial != self.serial() {
            return None;
        }
        let action = self.game.decision().options.get(index)?;
        let found = self.game.event_warning(action)?;
        let def = self.game.db().def(self.game.card(found.card).card);
        let effect = printed(def).or_else(|| def.text.as_ref().map(|t| t.effect.clone())).unwrap_or_default();
        Some(EventWarned {
            card: found.card,
            counter: found.counter,
            why: found.why,
            text: event_words(&def.name, found.why, found.counter, &effect),
        })
    }

    /// Zach's decision only: the bot's option count depends on its hidden cards, so this is
    /// false whenever the bot decides, however many options it has.
    pub fn only_choice(&self) -> bool {
        !self.read_only
            && self.deciding() == Some(self.me)
            && self.game.decision().options.len() == 1
    }

    /// Plays option `index` for me. `serial` is the decision the click was made for: a click
    /// from an earlier decision is refused, and every refusal leaves the session as it was.
    pub fn choose(&mut self, serial: u64, index: usize) -> Result<(), ChooseError> {
        if self.read_only {
            return Err(ChooseError::ReadOnly);
        }
        if self.deciding() != Some(self.me) {
            return Err(ChooseError::NotMyDecision);
        }
        if serial != self.serial() {
            return Err(ChooseError::Stale {
                now: self.serial(),
                got: serial,
            });
        }
        if index >= self.game.decision().options.len() {
            return Err(ChooseError::NoSuchOption(index));
        }
        self.apply_move(index, Mover::Me)
            .map_err(ChooseError::Illegal)
    }

    /// Puts the cards I'm putting back in `order`, left first: to the bottom they end up top to
    /// bottom in that order, and on top the first one becomes the top card. Each placement is a
    /// move of mine, recorded like any other, and once the rest of `order` is the engine's own
    /// order it is kept as it is.
    ///
    /// Before any move, it refuses a decision that isn't mine, a stale `serial`, a decision that
    /// isn't a put-back, and an order that isn't exactly the cards left; those refusals change
    /// nothing. The placements after are the engine's own options. If the engine refused one
    /// anyway, the cards placed before it stay placed and the error comes back. It stops when
    /// this put-back ends, so a put-back the effect opens right after is left for its own order.
    pub fn arrange(&mut self, serial: u64, order: &[Uid]) -> Result<(), ChooseError> {
        if self.read_only {
            return Err(ChooseError::ReadOnly);
        }
        if self.deciding() != Some(self.me) {
            return Err(ChooseError::NotMyDecision);
        }
        if serial != self.serial() {
            return Err(ChooseError::Stale {
                now: self.serial(),
                got: serial,
            });
        }
        let (mut left, _) = self
            .game
            .arranging(self.me)
            .ok_or(ChooseError::WrongOrder)?;
        let mut wanted = order.to_vec();
        wanted.sort_unstable();
        left.sort_unstable();
        if wanted != left {
            return Err(ChooseError::WrongOrder);
        }
        for i in 0..order.len() {
            let offered = self.game.arranging(self.me).map(|(left, _)| left);
            let Some(next) = next_placement(offered.as_deref(), &order[i..]) else {
                break;
            };
            let index = self
                .game
                .decision()
                .options
                .iter()
                .position(|&a| a == next.action)
                .ok_or(ChooseError::WrongOrder)?;
            self.apply_move(index, Mover::Me)
                .map_err(ChooseError::Illegal)?;
            if next.last {
                break;
            }
        }
        Ok(())
    }

    /// Gives `count` DON!! to `target`, each as one "Give 1 DON!!" move of mine, recorded like any
    /// other. Before any move, it refuses a decision that isn't mine, a stale `serial`, a target
    /// with no "Give 1 DON!!" option, a count of 0 and more than my active DON!!; those refusals
    /// change nothing. It stops early once the decision is another one: not mine, or without that
    /// option. Returns how many it gave.
    pub fn give_don(&mut self, serial: u64, target: Uid, count: u8) -> Result<u8, ChooseError> {
        if self.read_only {
            return Err(ChooseError::ReadOnly);
        }
        if self.deciding() != Some(self.me) {
            return Err(ChooseError::NotMyDecision);
        }
        if serial != self.serial() {
            return Err(ChooseError::Stale {
                now: self.serial(),
                got: serial,
            });
        }
        let give = Action::AttachDon(target);
        if count == 0
            || count > self.game.don(self.me).active
            || !self.game.decision().options.contains(&give)
        {
            return Err(ChooseError::CantGiveDon);
        }
        let mut given = 0;
        while given < count && self.serial() == serial + u64::from(given) {
            let index = match self.deciding() {
                Some(seat) if seat == self.me => {
                    self.game.decision().options.iter().position(|&a| a == give)
                }
                _ => None,
            };
            let Some(index) = index else { break };
            self.apply_move(index, Mover::Me)
                .map_err(ChooseError::Illegal)?;
            given += 1;
        }
        Ok(given)
    }

    /// The cards `attacker` can attack now: the engine's own targets, read on a copy of the game
    /// after `Attack(attacker)`. Empty unless I decide and that attack is offered.
    pub fn attack_targets(&self, attacker: Uid) -> Vec<Uid> {
        if self.read_only || self.deciding() != Some(self.me) {
            return Vec::new();
        }
        let attack = Action::Attack(attacker);
        if !self.game.decision().options.contains(&attack) {
            return Vec::new();
        }
        let mut copy = self.game.clone();
        if copy.apply(&attack).is_err() || copy.outcome().is_some() || copy.decision().actor != self.me {
            return Vec::new();
        }
        copy.decision()
            .options
            .iter()
            .filter_map(|a| match *a {
                Action::Pick(t) if t < ORDER_BASE => Some(t),
                _ => None,
            })
            .collect()
    }

    /// Declares the attack of `attacker` on `target`: `Attack(attacker)` and then `Pick(target)`,
    /// both moves of mine, recorded like any other.
    ///
    /// Before any move, it refuses a replay, a decision that isn't mine, a stale `serial`, an
    /// attacker that can't attack and a target the attack doesn't offer; those refusals change
    /// nothing. If a card asks something between the two moves, it stops after the first and the
    /// question is asked as any other.
    pub fn attack(&mut self, serial: u64, attacker: Uid, target: Uid) -> Result<(), ChooseError> {
        if self.read_only {
            return Err(ChooseError::ReadOnly);
        }
        if self.deciding() != Some(self.me) {
            return Err(ChooseError::NotMyDecision);
        }
        if serial != self.serial() {
            return Err(ChooseError::Stale {
                now: self.serial(),
                got: serial,
            });
        }
        let attack = Action::Attack(attacker);
        let index = self.game.decision().options.iter().position(|&a| a == attack);
        let Some(index) = index.filter(|_| self.attack_targets(attacker).contains(&target)) else {
            return Err(ChooseError::CantAttack);
        };
        self.apply_move(index, Mover::Me).map_err(ChooseError::Illegal)?;
        let pick = Action::Pick(target);
        let index = match self.deciding() {
            Some(seat) if seat == self.me => self.game.decision().options.iter().position(|&a| a == pick),
            _ => None,
        };
        if let Some(index) = index {
            self.apply_move(index, Mover::Me).map_err(ChooseError::Illegal)?;
        }
        Ok(())
    }

    /// Plays `picks`, cards of my step that picks several (ruling R39), in that order, each as a
    /// recorded move, then the step's "Done choosing" when it still asks after the last one.
    ///
    /// All or nothing: before any move it refuses a decision that isn't mine, a stale `serial`, a
    /// decision that isn't such a step, and cards it doesn't take (`PickError`). It tries the
    /// whole list on a copy of the game first, so a card the step stops offering after the
    /// cards before it is refused too. Returns how many cards it picked.
    pub fn choose_many(&mut self, serial: u64, picks: &[Uid]) -> Result<u8, ChooseError> {
        if self.read_only {
            return Err(ChooseError::ReadOnly);
        }
        if self.deciding() != Some(self.me) {
            return Err(ChooseError::NotMyDecision);
        }
        if serial != self.serial() {
            return Err(ChooseError::Stale {
                now: self.serial(),
                got: serial,
            });
        }
        let refused = ChooseError::Picks;
        let many = many_picks(&self.game, self.me).ok_or(refused(PickError::NoStep))?;
        if picks.is_empty() {
            return Err(refused(PickError::Empty));
        }
        if picks
            .iter()
            .enumerate()
            .any(|(i, u)| picks[..i].contains(u))
        {
            return Err(refused(PickError::Repeated));
        }
        if picks.iter().any(|u| !many.cards.contains(u)) {
            return Err(refused(PickError::NotOffered));
        }
        if picks.len() > many.most {
            return Err(refused(PickError::TooMany));
        }
        if !many.takes(picks.len()) {
            return Err(refused(PickError::TooFew));
        }
        let key = step_key(&self.game, self.me);
        self.try_picks(picks).map_err(refused)?;
        for &uid in picks {
            let index = self
                .game
                .decision()
                .options
                .iter()
                .position(|&a| a == Action::Pick(uid))
                .ok_or(refused(PickError::NotOffered))?;
            self.apply_move(index, Mover::Me)
                .map_err(ChooseError::Illegal)?;
        }
        let done = done_option(&self.game, self.me);
        if step_key(&self.game, self.me) == key
            && let Some(done) = done
        {
            self.apply_move(done, Mover::Me)
                .map_err(ChooseError::Illegal)?;
        }
        Ok(u8::try_from(picks.len()).unwrap_or(u8::MAX))
    }

    /// Whether `picks` can be picked one after another in my step that picks several: each is a
    /// card the step offers when its turn comes. The board lets a card be selected only when it
    /// fits after the cards selected before it.
    pub fn picks_fit(&self, picks: &[Uid]) -> bool {
        !self.read_only && self.deciding() == Some(self.me) && self.try_picks(picks).is_ok()
    }

    /// Plays `picks` on a copy of the game, each while the step asking now still asks and
    /// offers it.
    fn try_picks(&self, picks: &[Uid]) -> Result<(), PickError> {
        let key = step_key(&self.game, self.me).ok_or(PickError::NoStep)?;
        let mut trial = self.game.clone();
        for &uid in picks {
            let pick = Action::Pick(uid);
            if step_key(&trial, self.me).as_ref() != Some(&key)
                || !trial.decision().options.contains(&pick)
            {
                return Err(PickError::NotOffered);
            }
            trial.apply(&pick).map_err(|_| PickError::NotOffered)?;
        }
        Ok(())
    }

    /// The rule that plays my decision at once, whatever the only-choice switch says: a card
    /// choice whose one option is "Done choosing" (ruling R28), a block whose one option is "Don't
    /// block" (ruling R37), or the first question of an effect I used already this turn that would
    /// do nothing but cost me again, or the order of waiting effects that would all be skipped so
    /// (ruling R73). Never the bot's.
    pub fn at_once(&self) -> Option<AtOnce> {
        self.rule(false)
    }

    /// `at_once`, or with `as_if_not_asked` what it would be at a question had I not pressed Ask
    /// me again: that is the rule a "no" is logged by, so that it depends on the game and not on
    /// who played it. The order is not: it is asked after Ask me again, and what Zach picks then is
    /// their own line.
    fn rule(&self, as_if_not_asked: bool) -> Option<AtOnce> {
        if self.read_only || self.deciding() != Some(self.me) {
            return None;
        }
        let by_rule = match self.game.decision().options[..] {
            [
                Action::Button {
                    kind: ButtonKind::NoBlocker,
                    ..
                },
            ] => Some(AtOnce::NoBlocker),
            [Action::Button { kind, .. }]
                if kind != ButtonKind::Cancel && self.game.effect_step(self.me).is_some() =>
            {
                Some(AtOnce::NothingToChoose)
            }
            _ => None,
        };
        by_rule
            .or_else(|| self.repeat(as_if_not_asked).map(AtOnce::Repeat))
            .or_else(|| self.order().map(AtOnce::Order))
    }

    /// The question I'm at, when the board answers it: it is the first of an effect the game
    /// raised that I used already this turn (and didn't ask to be asked about again), and a trial
    /// on a copy of my view finds that using it again changes nothing but the price.
    fn repeat(&self, as_if_not_asked: bool) -> Option<OptionalUse> {
        let ask = self.game.optional_use(self.me)?;
        let key = self.effect_key(&ask);
        let skips = self.trialed(|| {
            (self.is_used(&key) && pointless(&self.game, self.me, &ask, &|a| self.repeats(a)))
                .then(|| vec![key.clone()])
        })?;
        (as_if_not_asked || !skips.iter().any(|key| self.is_again(key))).then_some(ask)
    }

    /// The effect that goes first when I'm at the order of my waiting effects and each of them
    /// would be skipped at its own question: the trial plays each pick on a copy of my view. Never
    /// after Ask me again for one of them, so a line that says none would be used again is true of
    /// every move that carries it.
    fn order(&self) -> Option<Uid> {
        let options = &self.game.decision().options;
        if !is_order(options) {
            return None;
        }
        let skips = self.trialed(|| {
            let asks = order_skips(&self.game, self.me, &|ask| self.repeats(ask))?;
            Some(asks.iter().map(|ask| self.effect_key(ask)).collect())
        })?;
        if skips.iter().any(|key| self.is_again(key)) {
            return None;
        }
        let Action::Pick(first) = options[0] else {
            return None;
        };
        self.game
            .action_choices()
            .get((first - ORDER_BASE) as usize)
            .copied()
    }

    /// The trial's answer, worked out once for each decision: the board asks for it every frame.
    fn trialed(&self, work: impl FnOnce() -> Option<Vec<Key>>) -> Option<Vec<Key>> {
        let serial = self.serial();
        let mut known = self.trial.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, answer)) = &*known
            && *at == serial
        {
            return answer.clone();
        }
        let answer = work();
        *known = Some((serial, answer.clone()));
        answer
    }

    /// Whether the question is of an effect I used this turn: one the board may answer for me.
    fn repeats(&self, ask: &OptionalUse) -> bool {
        self.is_used(&self.effect_key(ask))
    }

    fn is_used(&self, key: &Key) -> bool {
        Self::listed(&self.used, self.game.turn(), key)
    }

    fn is_again(&self, key: &Key) -> bool {
        Self::listed(&self.again, self.game.turn(), key)
    }

    fn listed(list: &[Used], turn: u32, key: &Key) -> bool {
        list.iter()
            .any(|(t, number, action)| *t == turn && (number, *action) == (&key.0, key.1))
    }

    /// The card's number without its art, and the effect's index: two cards of one number share
    /// their effects.
    fn effect_key(&self, ask: &OptionalUse) -> Key {
        (self.number(ask.card), ask.action)
    }

    fn number(&self, card: CardIdx) -> String {
        let id = &self.game.db().def(card).id;
        id.split('_').next().unwrap_or(id).to_owned()
    }

    /// The effects of `uid`'s card number I used this turn, and the ones among them I asked to be
    /// asked about again.
    fn used_by(&self, uid: Uid, list: &[Used]) -> Vec<Key> {
        let number = self.number(self.game.card(uid).card);
        let turn = self.game.turn();
        list.iter()
            .filter(|(t, n, _)| *t == turn && *n == number)
            .map(|(_, n, a)| (n.clone(), *a))
            .collect()
    }

    fn mine_on_the_table(&self, uid: Uid) -> bool {
        [ZoneKind::Leader, ZoneKind::Characters, ZoneKind::Stage]
            .into_iter()
            .any(|z| self.game.zone(self.me, z).iter().any(|&(u, _)| u == uid))
    }

    /// Whether `uid`, a card of mine on the table, has an effect I used this turn that the board
    /// would not ask about again and that can come up again this turn: pressing Ask me again
    /// makes it ask once (ruling R73).
    pub fn can_ask_again(&self, uid: Uid) -> bool {
        !self.read_only
            && self.game.outcome().is_none()
            && self.mine_on_the_table(uid)
            && !self.to_ask_again(uid).is_empty()
    }

    /// The effects of `uid`'s card I used this turn that Ask me again would still change.
    fn to_ask_again(&self, uid: Uid) -> Vec<Key> {
        self.used_by(uid, &self.used)
            .into_iter()
            .filter(|key| !self.is_again(key) && self.can_come_again(uid, key.1))
            .collect()
    }

    /// Whether `uid`'s action `action` can ask again this turn: an [On Play] effect can't, and a
    /// [Once Per Turn] one that is used up can't either.
    fn can_come_again(&self, uid: Uid, action: u8) -> bool {
        let card = self.game.card(uid);
        self.game
            .db()
            .def(card.card)
            .actions
            .get(usize::from(action))
            .is_some_and(|act| {
                !act.proc.on_play && !(act.proc.once_per_turn && card.used & (1 << action) != 0)
            })
    }

    /// Whether I pressed Ask me again for `uid`'s card, and the question hasn't come yet.
    pub fn asks_again(&self, uid: Uid) -> bool {
        !self.read_only && self.mine_on_the_table(uid) && !self.used_by(uid, &self.again).is_empty()
    }

    /// The board asks about `uid`'s effects I used this turn at the next question, once. It isn't
    /// saved, and it ends with the turn.
    pub fn ask_again(&mut self, uid: Uid) {
        if !self.can_ask_again(uid) {
            return;
        }
        let turn = self.game.turn();
        let keys = self.to_ask_again(uid);
        self.again.retain(|(t, ..)| *t == turn);
        for (number, action) in keys {
            self.again.push((turn, number, action));
        }
    }

    /// Notes that I answered `ask`, the question the game was at before my move `action`: it asks
    /// once more about an effect I asked to be asked about, and any answer but no uses the effect.
    fn answered(&mut self, turn: u32, ask: &OptionalUse, action: &Action) {
        let (number, index) = self.effect_key(ask);
        self.again.retain(|(_, n, a)| !(*n == number && *a == index));
        if is_cancel(action) {
            return;
        }
        self.used.retain(|(t, ..)| *t == turn);
        if !self
            .used
            .iter()
            .any(|(_, n, a)| *n == number && *a == index)
        {
            self.used.push((turn, number, index));
        }
    }

    /// Plays my decision when `at_once` names its rule, as a recorded move whose log line says
    /// why. A rule of ruling R73 plays the "no".
    pub fn play_at_once(&mut self) -> bool {
        let index = match self.at_once() {
            None => return false,
            Some(AtOnce::Repeat(_)) => {
                match self.game.decision().options.iter().position(is_cancel) {
                    Some(no) => no,
                    None => return false,
                }
            }
            Some(AtOnce::NoBlocker | AtOnce::NothingToChoose | AtOnce::Order(_)) => 0,
        };
        self.apply_move(index, Mover::Me).is_ok()
    }

    /// Whether my decision is a card choice with nothing to choose: its one option is "Done
    /// choosing". Never the bot's.
    pub fn nothing_to_choose(&self) -> bool {
        self.at_once() == Some(AtOnce::NothingToChoose)
    }

    /// Plays the "Done choosing" of a card choice of mine with nothing to choose, as a recorded
    /// move whose log line says so.
    pub fn play_nothing_to_choose(&mut self) -> bool {
        self.nothing_to_choose() && self.play_at_once()
    }

    /// Plays my move when it is my only option.
    pub fn choose_only(&mut self) -> bool {
        !self.read_only
            && self.deciding() == Some(self.me)
            && self.game.decision().options.len() == 1
            && self.apply_move(0, Mover::MeOnly).is_ok()
    }

    /// Plays one move for the bot when it decides.
    pub fn bot_move(&mut self) -> bool {
        if self.read_only || self.deciding() != Some(self.me.other()) {
            return false;
        }
        let pick = self.bot_pick();
        self.apply_move(pick, Mover::Bot)
            .unwrap_or_else(|e| panic!("the bot's offered option was refused: {e}"));
        true
    }

    /// What the bot picks now. It reads its own seat's view and nothing else.
    fn bot_pick(&mut self) -> usize {
        let view = self.game.view(self.me.other());
        self.bot.choose(&view, &self.game.decision().options)
    }

    /// The bot's line where its label would name a [Trigger] card of its that I don't know, and that card. The label is
    /// the bot's own: its answer to a [Trigger] question names the card it looks at (review C1), and its pick of an
    /// effect damage's question at an order question names the card in its hand (review of fix round 3, C1).
    fn bot_hidden_words(&self, action: &Action) -> Option<(String, Uid)> {
        let unknown = |card: Uid| !self.game.card(card).known[self.me.index()].identity;
        if let Some(card) = self.game.ordered_question(action) {
            return unknown(card).then(|| ("Resolve the [Trigger] question of a card in its hand first".to_owned(), card));
        }
        let card = self.game.trigger_question().or(self.game.trigger_chance()).filter(|&c| unknown(c))?;
        let words = match action {
            Action::Button { kind: ButtonKind::NoTrigger, .. } => "Add the card to its hand",
            // After effect damage the card is in the hand already (the sim's order).
            Action::Button { kind: ButtonKind::NoTriggerOutOfOrder, .. } => "Keep the card in its hand",
            Action::Button { kind: ButtonKind::Trigger | ButtonKind::TriggerOutOfOrder, .. } => "Activate the card's [Trigger]",
            _ => return None,
        };
        Some((words.to_owned(), card))
    }

    /// Applies option `index` and logs it: its choice line, then the events. Nothing changes
    /// when the game refuses.
    fn apply_move(&mut self, index: usize, mover: Mover) -> Result<(), Illegal> {
        let decision = self.game.decision();
        let action = decision.options[index];
        let label = step::words(&self.game, decision.actor, &action, &decision.labels[index]).label;
        // A choice of mine the board plays at once says why, whoever played it: the board, a
        // click, or a resume, which can't tell them apart. A "no" to a question the board would
        // have answered says it too, even after Ask me again: the line depends on the game only.
        // So does the first of the effects it would have ordered, but not after Ask me again,
        // when the effect is asked and may be used: that pick is Zach's own line. Only those two
        // are the board's answers to such questions.
        let why = self.rule(true).filter(|why| match why {
            AtOnce::Repeat(_) => is_cancel(&action),
            AtOnce::Order(_) => action == decision.options[0],
            AtOnce::NothingToChoose | AtOnce::NoBlocker => true,
        });
        let asked = self.game.optional_use(self.me);
        let turn = self.game.turn();
        let hidden_words = (mover == Mover::Bot).then(|| self.bot_hidden_words(&action)).flatten();
        let (kind, line, key) = match (mover, why) {
            (Mover::Me | Mover::MeOnly, Some(why)) => {
                (LogKind::MyChoice, self.at_once_line(why), true)
            }
            (Mover::Me, None) => (LogKind::MyChoice, format!("You: {label}"), false),
            (Mover::MeOnly, None) => (
                LogKind::MyChoice,
                format!("You: {label} (only choice)"),
                false,
            ),
            (Mover::Bot, _) => {
                let words = hidden_words.as_ref().map_or_else(|| step::bot_side(&label), |(words, _)| words.clone());
                (LogKind::BotChoice, format!("Bot: {words}"), false)
            }
        };
        // The card such a line leaves out, for a replay's check of an old line that named it.
        let hidden = hidden_words.map(|(_, card)| self.game.db().def(self.game.card(card).card).name.clone());
        // The line of a price in DON!! is the result of each pick, "You returned 1 active DON!!
        // to your DON!! deck.": the choice before it says the same, so it has no line.
        let price_pick = matches!(action, Action::PickDon(_))
            && self
                .game
                .effect_step(decision.actor)
                .is_some_and(|s| s.effect.don_minus > 0 || s.effect.optional_return_don);
        let line = match (mover, action) {
            (Mover::Bot, Action::PickDon(spot)) if !price_pick => {
                format!("Bot: {}", step::don_choice_line(&self.game, self.me, decision.actor, spot))
            }
            _ => line,
        };
        let events = self.game.apply(&action)?;
        self.deploying = match action {
            Action::Deploy(uid) if self.game.phase() == Phase::DeploySwap => Some(uid),
            _ if self.game.phase() == Phase::DeploySwap => self.deploying,
            _ => None,
        };
        self.playtest.saved.choices.push(index as u32);
        if let Some(ask) = asked.filter(|_| mover != Mover::Bot) {
            self.answered(turn, &ask, &action);
        }
        if !price_pick {
            self.push(kind, line, key, true);
            if let Some(last) = self.log.last_mut() {
                last.hidden = hidden;
            }
        }
        // The first line of a price's DON!! is its result, which opens the move.
        self.log_events(&events, price_pick);
        self.finish_if_over();
        Ok(())
    }

    /// "Crocodile & Mihawk's effect: no card can be chosen.", "You have no Blocker that can
    /// block."
    fn at_once_line(&self, why: AtOnce) -> String {
        match (why, self.game.resolving_for(self.me)) {
            (AtOnce::Repeat(ask), _) => format!(
                "{}'s effect wasn't used again: it would change nothing.",
                self.game.db().def(ask.card).name
            ),
            (AtOnce::Order(source), _) => format!(
                "{}'s effect goes first: the order doesn't matter, none would be used again.",
                self.game.db().def(self.game.card(source).card).name
            ),
            (AtOnce::NoBlocker, _) => "You have no Blocker that can block.".to_owned(),
            (AtOnce::NothingToChoose, Some(source)) => {
                let name = &self.game.db().def(self.game.card(source).card).name;
                format!("{name}'s effect: no card can be chosen.")
            }
            (AtOnce::NothingToChoose, None) => "The effect: no card can be chosen.".to_owned(),
        }
    }

    fn push(&mut self, kind: LogKind, text: String, key: bool, opens: bool) {
        if opens {
            self.playtest.opens.push(self.playtest.log.len());
        }
        self.playtest.log.push(text.clone());
        self.log.push(LogLine { text, kind, key, opens, hidden: None });
    }

    /// The lines of what happened. The game's end has one line, the result `finish_if_over`
    /// writes, so its event has none.
    fn log_events(&mut self, events: &[Event], opens_move: bool) {
        for (n, event) in events
            .iter()
            .filter(|e| !matches!(e, Event::PhaseChanged(_) | Event::GameOver(_)))
            .enumerate()
        {
            let text = event_text(event, events, &self.game, self.me);
            self.push(LogKind::Event, text, is_key(event, events), opens_move && n == 0);
        }
    }

    /// Writes the result line and marks the file finished, once.
    fn finish_if_over(&mut self) {
        if let Some(outcome) = self.game.outcome()
            && self.playtest.result.is_none()
        {
            let text = result_text(self.me, outcome);
            self.push(LogKind::Result, text.clone(), true, false);
            self.playtest.result = Some(text);
        }
    }

    pub fn board(&self, show_all: bool) -> Board {
        let mut board = build_board(&self.game, self.me, show_all);
        if self.read_only && !board.my_decision {
            board.popup = bot_window(&self.game, self.me, show_all);
        }
        // The question names the card that waits for room, which only I know in my own play.
        if let Some(uid) = self.deploying
            && self.game.phase() == Phase::DeploySwap
            && self.deciding() == Some(self.me)
        {
            let name = &self.game.db().def(self.game.card(uid).card).name;
            board.status = format!("Field is full: trash a Character to make room for {name}");
        }
        board
    }

    /// Why-not lines for a card on the screen `board(show_all)` draws.
    pub fn why_not(&self, uid: Uid, show_all: bool) -> Vec<String> {
        why_not_lines(&self.game, self.me, uid, show_all)
    }

    pub fn detail(&self, card: CardIdx) -> CardDetail {
        card_detail(self.game.db(), card)
    }

    pub fn log(&self) -> &[LogLine] {
        &self.log
    }

    /// Marks this point of the game, and returns the flag's number, from 1.
    pub fn flag(&mut self, note: &str) -> usize {
        if self.read_only {
            return 0;
        }
        let number = self.playtest.flags.len() + 1;
        let decision = self.playtest.saved.choices.len();
        self.playtest.flags.push(Flag {
            decision,
            turn: self.game.turn(),
            note: note.to_owned(),
        });
        self.push(
            LogKind::Flag,
            format!("Flag {number} saved at move {decision}."),
            true,
            false,
        );
        number
    }

    /// I give up. The game ends, and nothing is recorded as a move. A finished game is left as
    /// it is.
    pub fn concede(&mut self) {
        if !self.read_only && self.game.outcome().is_none() {
            let events = self.game.concede(self.me);
            self.log_events(&events, false);
            self.finish_if_over();
        }
    }

    /// The name this game's file is saved under.
    pub fn file_name(&self) -> String {
        self.playtest.file_name()
    }

    pub fn playtest(&self) -> &Playtest {
        &self.playtest
    }

    /// The names of the two decks whose cards this game holds, `[mine, the AI's]`: the game's own
    /// record, so a label made from it can't name another deck than the one on its side.
    pub fn deck_names(&self) -> &[String; 2] {
        &self.playtest.deck_names
    }

    /// Writes the file to `dir/<file_name>`, whole or not at all.
    pub fn save(&self, dir: &Path) -> std::io::Result<PathBuf> {
        if self.read_only {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "a replay is never saved",
            ));
        }
        std::fs::create_dir_all(dir)?;
        let path = dir.join(self.playtest.file_name());
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_string_pretty(&self.playtest)?)?;
        std::fs::rename(&temp, &path)?;
        Ok(path)
    }

    /// The real game, hidden cards and all, for `cases` only: a case reads the labels of
    /// whoever decides. Never public, so the bot's labels stay off the app's API.
    pub(crate) fn game_ref(&self) -> &Game {
        &self.game
    }

    /// Plays option `index` for whoever decides, through the path every move takes, and returns
    /// the log lines that move made. For `cases` only.
    pub(crate) fn play_for_case(&mut self, index: usize) -> Result<Vec<String>, String> {
        let options = if self.deciding().is_some() {
            self.game.decision().options.len()
        } else {
            0
        };
        if index >= options {
            return Err(format!("there is no option {index} of {options}"));
        }
        let mover = if self.deciding() == Some(self.me) {
            Mover::Me
        } else {
            Mover::Bot
        };
        let from = self.log.len();
        self.apply_move(index, mover).map_err(|e| e.to_string())?;
        Ok(self.log[from..].iter().map(|l| l.text.clone()).collect())
    }

    /// The real game, hidden cards and all. For tests only.
    #[cfg(feature = "testing")]
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// Plays `action` as the bot's own move, where its random pick wouldn't. Nothing is played
    /// when the bot isn't deciding or doesn't offer `action`. For tests only.
    #[cfg(feature = "testing")]
    pub fn bot_plays(&mut self, action: Action) -> bool {
        if self.read_only || self.deciding() != Some(self.me.other()) {
            return false;
        }
        let Some(index) = self.game.decision().options.iter().position(|&a| a == action) else {
            return false;
        };
        self.apply_move(index, Mover::Bot).is_ok()
    }

    /// This session with `names` for its decks, `[mine, the AI's]`. For tests only.
    #[cfg(feature = "testing")]
    pub fn named(mut self, names: [&str; 2]) -> Session {
        self.playtest.deck_names = names.map(str::to_owned);
        self
    }

    /// A session around `game`, which a test built for a position random games don't reach.
    /// Its file records no deal, so it can't be resumed. For tests only.
    #[cfg(feature = "testing")]
    pub fn around(game: Game, me: Seat) -> Session {
        let saved = SavedGame::new(game.db(), [String::new(), String::new()], me, 0);
        Session {
            game,
            me,
            bot: bot_for(0, me),
            playtest: Playtest {
                format: FORMAT,
                saved,
                me,
                deck_names: [String::new(), String::new()],
                started_unix: 0,
                flags: Vec::new(),
                log: Vec::new(),
                opens: Vec::new(),
                result: None,
                copied_from: None,
            },
            log: Vec::new(),
            read_only: false,
            used: Vec::new(),
            again: Vec::new(),
            trial: Mutex::new(None),
            deploying: None,
        }
    }
}

/// Keeps the cards of a put-back not placed yet in the order they're laid out.
const KEEP_THE_REST: Action = Action::Button {
    kind: ButtonKind::FinalizeTopDeck,
    choice: -1,
};

/// One move of a put-back: the engine's action, and whether the put-back ends with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placement {
    action: Action,
    last: bool,
}

/// The next move of a put-back whose cards not placed yet go in the order `rest`, given the
/// cards of the put-back the engine offers me now, in its order.
/// `None` once the offer isn't exactly `rest`'s cards: this put-back has ended, and anything
/// offered now is another one, which is not this order's to place.
fn next_placement(offered: Option<&[Uid]>, rest: &[Uid]) -> Option<Placement> {
    let offered = offered?;
    if offered.len() != rest.len() || !offered.iter().all(|u| rest.contains(u)) {
        return None;
    }
    Some(if offered == rest {
        Placement {
            action: KEEP_THE_REST,
            last: true,
        }
    } else {
        // With two left, placing one leaves one, which the engine places itself.
        Placement {
            action: Action::Pick(rest[0]),
            last: rest.len() <= 2,
        }
    })
}

/// `text` as the page says it: "AI" where a game saved before said "the bot". The file keeps its
/// words.
pub fn ai_words(text: &str) -> String {
    text.replace("the bot", "the AI").replace("The bot", "The AI")
}

/// The result line, as Zach reads it.
fn result_text(me: Seat, outcome: Outcome) -> String {
    let loser_words =
        |loser: Seat, mine: &str, theirs: &str| if loser == me { mine } else { theirs }.to_owned();
    let head = match outcome.winner {
        Some(winner) if winner == me => "You won",
        Some(_) => "You lost",
        None => "Draw",
    };
    let why = match (outcome.reason, outcome.winner) {
        (EndReason::LifeOut, Some(w)) => {
            loser_words(w.other(), "your Life ran out", "the AI's Life ran out")
        }
        (EndReason::DeckOut, Some(w)) => {
            loser_words(w.other(), "your deck ran out", "the AI's deck ran out")
        }
        (EndReason::Concede, Some(w)) => loser_words(w.other(), "you conceded", "the AI conceded"),
        (EndReason::DeckOut, None) => "both decks ran out".to_owned(),
        (EndReason::LifeOut | EndReason::Concede, None) => "both players lost at once".to_owned(),
    };
    format!("{head}: {why}.")
}

/// Whether the simple log keeps `event`'s line. `batch` is every event of its move. A card's
/// move is left out when another line of the move already shows it: a play, a counter or a K.O.
/// of that card, the reveal or effect of an Event used from the hand, or the deal around a
/// mulligan.
fn is_key(event: &Event, batch: &[Event]) -> bool {
    match *event {
        Event::Moved { uid, from, .. } => !batch.iter().any(|other| match *other {
            Event::Played { uid: u, .. }
            | Event::Countered { uid: u, .. }
            | Event::LifeTaken { uid: u, .. }
            | Event::KOd { uid: u } => u == uid,
            Event::Revealed { uid: u } | Event::EffectStarted { uid: u, .. } => {
                u == uid && from == ZoneKind::Hand
            }
            Event::Mulligan { .. } => true,
            _ => false,
        }),
        Event::TurnStarted { .. }
        | Event::Mulligan { .. }
        | Event::Played { .. }
        | Event::Revealed { .. }
        | Event::Attacked { .. }
        | Event::Blocked { .. }
        | Event::DefenderChanged { .. }
        | Event::LifeTaken { .. }
        | Event::LifeFlipped { .. }
        | Event::LifeTrashed { uid: None, .. }
        | Event::Countered { .. }
        | Event::PowersCompared { .. }
        | Event::KOd { .. }
        | Event::Damaged { .. }
        | Event::EffectStarted { .. }
        | Event::RestedDonAdded { .. }
        | Event::RestedDonAttached { .. }
        | Event::RestedByEffect { .. }
        | Event::Activated { .. }
        | Event::DonActivated { .. }
        | Event::DonToDeck { .. }
        | Event::Frozen { .. }
        | Event::DonFrozen { .. }
        | Event::GainedRush { .. }
        | Event::GameOver(_) => true,
        // With a card the move of the card shows it (the trash is open); with none this line is all.
        Event::LifeTrashed { uid: Some(_), .. }
        | Event::Drew { .. }
        | Event::DonAdded { .. }
        | Event::DonAttached { .. }
        | Event::DonRested { .. }
        | Event::DonReturned { .. }
        | Event::Rested { .. }
        | Event::Refreshed { .. }
        | Event::BattleEnded
        | Event::EffectEnded { .. }
        | Event::PriceUnpaid { .. }
        | Event::ConditionUnmet { .. }
        | Event::PhaseChanged(_) => false,
    }
}

/// Whether the file has Zach's own pick of the first waiting effect where the replay, which can't
/// know Ask me again, wrote the board's order line: the pick stays Zach's, for the effect was asked
/// and may have been used.
fn picked_by_me_not_the_board(replayed: &LogLine, saved: &str) -> bool {
    replayed
        .text
        .strip_suffix("'s effect goes first: the order doesn't matter, none would be used again.")
        .is_some_and(|name| saved == format!("You: Resolve {name}'s effect first"))
}

/// The log as the file kept it, with kinds and keys again: each saved line takes them from the
/// line the replay made for it. A saved line the replay didn't make is a flag line. A line of
/// mine may carry the " (only choice)" note the replay can't know.
fn restore_log(replayed: Vec<LogLine>, saved: &[String]) -> Vec<LogLine> {
    let mut replayed = replayed.into_iter().peekable();
    let mut log = Vec::with_capacity(saved.len());
    for text in saved {
        let same = replayed.peek().is_some_and(|line| {
            line.text == *text
                || (line.kind == LogKind::MyChoice
                    && *text == format!("{} (only choice)", line.text))
        });
        if same && let Some(line) = replayed.next() {
            log.push(LogLine {
                text: text.clone(),
                ..line
            });
        } else if let Some(line) = replayed.next_if(|line| picked_by_me_not_the_board(line, text)) {
            log.push(LogLine {
                text: text.clone(),
                key: false,
                ..line
            });
        } else if text.starts_with("Flag ") {
            log.push(LogLine {
                text: text.clone(),
                kind: LogKind::Flag,
                key: true,
                opens: false,
                hidden: None,
            });
        } else if let Some(line) = replayed.next() {
            log.push(line);
        }
    }
    log.extend(replayed);
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placing(uid: Uid, last: bool) -> Option<Placement> {
        Some(Placement {
            action: Action::Pick(uid),
            last,
        })
    }

    #[test]
    fn a_put_back_places_the_rest_of_the_order() {
        assert_eq!(
            next_placement(Some(&[1, 2, 3]), &[1, 2, 3]),
            Some(Placement {
                action: KEEP_THE_REST,
                last: true
            }),
            "the rest is already in order: keep it, and that ends the put-back"
        );
        assert_eq!(
            next_placement(Some(&[1, 2, 3]), &[3, 1, 2]),
            placing(3, false),
            "otherwise the first card of the rest goes next"
        );
        assert_eq!(next_placement(None, &[2, 1]), None, "nothing is offered");
    }

    /// With two cards left, placing one makes the engine place the other itself.
    #[test]
    fn a_put_back_ends_when_the_engine_places_the_last_card() {
        assert_eq!(next_placement(Some(&[1, 2]), &[2, 1]), placing(2, true));
    }

    /// Another put-back offered right after this one ended is not this one.
    #[test]
    fn a_put_back_never_acts_on_the_next_one() {
        assert_eq!(next_placement(Some(&[7, 8]), &[2, 1]), None);
        assert_eq!(
            next_placement(Some(&[7, 8, 9]), &[1]),
            None,
            "after the engine placed the last card"
        );
    }
}
