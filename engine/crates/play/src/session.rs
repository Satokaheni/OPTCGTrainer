//! A test game: Zach's moves, the bot's moves, the log and the flags, saved after every move.
//!
//! The session is the only holder of the `Game`. Its public calls answer from Zach's seat: the
//! bot's options, labels and hidden cards stay inside, and the bot's pick reaches the log only
//! as a `BotChoice` line.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use optcg_cards::{CardDb, CardIdx, DeckError, Unsupported};
use optcg_core::bot::{RandomBot, first_player};
use optcg_core::save::{ReplayError, SavedGame};
use optcg_core::{
    Action, ButtonKind, EndReason, Event, Game, Illegal, Outcome, Seat, Uid, ZoneKind,
};

use crate::board::{Board, build_board};
use crate::decks::{DeckFile, Refusal, vet};
use crate::detail::{CardDetail, card_detail};
use crate::log::{LogKind, LogLine, event_text};
use crate::options::{OptionView, my_options};
use crate::playtest::{FORMAT, Flag, Playtest};
use crate::step::{self, many_picks, step_key};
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
    /// The cards sent for a step that picks several (ruling R39) aren't a set it takes.
    Picks(PickError),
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
            ChooseError::Picks(why) => write!(f, "Those cards can't be picked together: {why:?}."),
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
                "the bot would choose differently at move {step}, so this game can't continue as saved"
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
        for file in [&setup.mine, &setup.bots] {
            vet(&file.text, &db).map_err(|refusal| match refusal {
                Refusal::Unreadable(error) => StartError::Deck {
                    name: file.name.clone(),
                    error,
                },
                Refusal::Cards { refused, .. } => StartError::Unsupported {
                    name: file.name.clone(),
                    refused,
                },
            })?;
        }
        let me = setup.me;
        let first = match setup.first {
            First::Me => me,
            First::Bot => me.other(),
            First::CoinFlip => first_player(setup.seed),
        };
        let mut decks = [String::new(), String::new()];
        decks[me.index()].clone_from(&setup.mine.text);
        decks[me.other().index()].clone_from(&setup.bots.text);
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
                result: None,
            },
            log: Vec::new(),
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
            result,
        } = playtest;
        saved.replay(Arc::clone(&db)).map_err(ResumeError::Replay)?;
        let choices = std::mem::take(&mut saved.choices);
        let game = saved.replay(db).map_err(ResumeError::Replay)?;
        let mut session = Session {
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
                result: None,
            },
            log: Vec::new(),
        };
        for (step, &choice) in choices.iter().enumerate() {
            let index = choice as usize;
            let mover = if session.deciding() == Some(me.other()) {
                if session.bot_pick() != index {
                    return Err(ResumeError::BotDisagrees { step });
                }
                Mover::Bot
            } else {
                Mover::Me
            };
            let options = session.game.decision().options.len();
            session.apply_move(index, mover).map_err(|e| {
                ResumeError::Replay(ReplayError::BadChoice {
                    step,
                    choice,
                    options,
                    refused: Some(e.to_string()),
                })
            })?;
        }
        if result.is_some() {
            session.concede();
        }
        session.log = restore_log(std::mem::take(&mut session.log), &saved_log);
        session.playtest.log = session.log.iter().map(|l| l.text.clone()).collect();
        session.playtest.flags = flags;
        Ok(session)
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
            None => Waiting::Over(self.playtest.result.clone().unwrap_or_default()),
        }
    }

    /// My buttons. Empty unless I decide.
    pub fn options(&self) -> Vec<OptionView> {
        my_options(&self.game, self.me)
    }

    /// Zach's decision only: the bot's option count depends on its hidden cards, so this is
    /// false whenever the bot decides, however many options it has.
    pub fn only_choice(&self) -> bool {
        self.deciding() == Some(self.me) && self.game.decision().options.len() == 1
    }

    /// Plays option `index` for me. `serial` is the decision the click was made for: a click
    /// from an earlier decision is refused, and every refusal leaves the session as it was.
    pub fn choose(&mut self, serial: u64, index: usize) -> Result<(), ChooseError> {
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

    /// Plays `picks`, cards of my step that picks several (ruling R39), in that order, each as a
    /// recorded move, then the step's "Done choosing" when it still asks after the last one.
    ///
    /// All or nothing: before any move it refuses a decision that isn't mine, a stale `serial`, a
    /// decision that isn't such a step, and cards it doesn't take (`PickError`). It tries the
    /// whole list on a copy of the game first, so a card the step stops offering after the
    /// cards before it is refused too. Returns how many cards it picked.
    pub fn choose_many(&mut self, serial: u64, picks: &[Uid]) -> Result<u8, ChooseError> {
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
        let done =
            self.game.decision().options.iter().position(
                |a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel),
            );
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
        self.deciding() == Some(self.me) && self.try_picks(picks).is_ok()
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
    /// choice whose one option is "Done choosing" (ruling R28), or a block whose one option is
    /// "Don't block" (ruling R37). Never the bot's.
    pub fn at_once(&self) -> Option<AtOnce> {
        if self.deciding() != Some(self.me) {
            return None;
        }
        match self.game.decision().options[..] {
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
        }
    }

    /// Plays my decision when `at_once` names its rule, as a recorded move whose log line says
    /// why.
    pub fn play_at_once(&mut self) -> bool {
        self.at_once().is_some() && self.apply_move(0, Mover::Me).is_ok()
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
        self.deciding() == Some(self.me)
            && self.game.decision().options.len() == 1
            && self.apply_move(0, Mover::MeOnly).is_ok()
    }

    /// Plays one move for the bot when it decides.
    pub fn bot_move(&mut self) -> bool {
        if self.deciding() != Some(self.me.other()) {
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

    /// Applies option `index` and logs it: its choice line, then the events. Nothing changes
    /// when the game refuses.
    fn apply_move(&mut self, index: usize, mover: Mover) -> Result<(), Illegal> {
        let decision = self.game.decision();
        let action = decision.options[index];
        let label = step::words(&self.game, decision.actor, &action, &decision.labels[index]).label;
        // A choice of mine the board plays at once says why, whoever played it: the board, a
        // click, or a resume, which can't tell them apart.
        let (kind, line, key) = match (mover, self.at_once()) {
            (Mover::Me | Mover::MeOnly, Some(why)) => {
                (LogKind::MyChoice, self.at_once_line(why), true)
            }
            (Mover::Me, None) => (LogKind::MyChoice, format!("You: {label}"), false),
            (Mover::MeOnly, None) => (
                LogKind::MyChoice,
                format!("You: {label} (only choice)"),
                false,
            ),
            (Mover::Bot, _) => (LogKind::BotChoice, format!("Bot: {label}"), false),
        };
        let events = self.game.apply(&action)?;
        self.playtest.saved.choices.push(index as u32);
        self.push(kind, line, key);
        self.log_events(&events);
        self.finish_if_over();
        Ok(())
    }

    /// "Crocodile & Mihawk's effect: no card can be chosen.", "You have no Blocker that can
    /// block."
    fn at_once_line(&self, why: AtOnce) -> String {
        match (why, self.game.resolving_for(self.me)) {
            (AtOnce::NoBlocker, _) => "You have no Blocker that can block.".to_owned(),
            (AtOnce::NothingToChoose, Some(source)) => {
                let name = &self.game.db().def(self.game.card(source).card).name;
                format!("{name}'s effect: no card can be chosen.")
            }
            (AtOnce::NothingToChoose, None) => "The effect: no card can be chosen.".to_owned(),
        }
    }

    fn push(&mut self, kind: LogKind, text: String, key: bool) {
        self.playtest.log.push(text.clone());
        self.log.push(LogLine { text, kind, key });
    }

    /// The lines of what happened. The game's end has one line, the result `finish_if_over`
    /// writes, so its event has none.
    fn log_events(&mut self, events: &[Event]) {
        for event in events
            .iter()
            .filter(|e| !matches!(e, Event::PhaseChanged(_) | Event::GameOver(_)))
        {
            let text = event_text(event, events, &self.game, self.me);
            self.push(LogKind::Event, text, is_key(event, events));
        }
    }

    /// Writes the result line and marks the file finished, once.
    fn finish_if_over(&mut self) {
        if let Some(outcome) = self.game.outcome()
            && self.playtest.result.is_none()
        {
            let text = result_text(self.me, outcome);
            self.push(LogKind::Result, text.clone(), true);
            self.playtest.result = Some(text);
        }
    }

    pub fn board(&self, show_all: bool) -> Board {
        build_board(&self.game, self.me, show_all)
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
        );
        number
    }

    /// I give up. The game ends, and nothing is recorded as a move. A finished game is left as
    /// it is.
    pub fn concede(&mut self) {
        if self.game.outcome().is_none() {
            let events = self.game.concede(self.me);
            self.log_events(&events);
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

    /// Writes the file to `dir/<file_name>`, whole or not at all.
    pub fn save(&self, dir: &Path) -> std::io::Result<PathBuf> {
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
                result: None,
            },
            log: Vec::new(),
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
            loser_words(w.other(), "your Life ran out", "the bot's Life ran out")
        }
        (EndReason::DeckOut, Some(w)) => {
            loser_words(w.other(), "your deck ran out", "the bot's deck ran out")
        }
        (EndReason::Concede, Some(w)) => loser_words(w.other(), "you conceded", "the bot conceded"),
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
        | Event::Countered { .. }
        | Event::PowersCompared { .. }
        | Event::KOd { .. }
        | Event::Damaged { .. }
        | Event::EffectStarted { .. }
        | Event::GameOver(_) => true,
        Event::Drew { .. }
        | Event::DonAdded { .. }
        | Event::DonAttached { .. }
        | Event::DonRested { .. }
        | Event::DonReturned { .. }
        | Event::Rested { .. }
        | Event::Refreshed { .. }
        | Event::BattleEnded
        | Event::EffectEnded { .. }
        | Event::PhaseChanged(_) => false,
    }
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
        } else if text.starts_with("Flag ") {
            log.push(LogLine {
                text: text.clone(),
                kind: LogKind::Flag,
                key: true,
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
