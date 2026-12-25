//! What the screens ask for, as `UiCommand` messages, and the game they act on, `Play`.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::picking::PickingSystems;
use bevy::prelude::*;
use optcg_cards::{CardDb, CardIdx};
use optcg_core::Uid;
use optcg_play::board::{ArrangeView, Board};
use optcg_play::decks::DeckFile;
use optcg_play::playtest::Playtest;
use optcg_play::replay::Replay;
use optcg_play::session::{ChooseError, First, GameSetup, Session, Waiting};

use crate::arrange::reorder;
use crate::driver::{BotSpeed, Wait};
use crate::replay::Replaying;
use crate::{Library, Screen};

#[derive(Message, Clone, Debug, PartialEq)]
pub enum UiCommand {
    Start(GameSetup),
    /// `Start`, for decks of which some were picked at random: the board says so in the labels.
    StartWith(GameSetup, AtRandom),
    Continue(PathBuf),
    /// Opens a saved game as a replay: look only, and the file is never written (ruling R64).
    OpenReplay(PathBuf),
    /// Shows move `k` of the replay, paused. A `k` past the moves it reaches shows the last.
    ReplayTo(usize),
    /// Plays or pauses the replay. Play at its last move starts again from the first.
    TogglePlaying,
    /// Plays a new game on from the move on screen, in a new file (ruling R68). The replay bar's
    /// button.
    PlayFromHere,
    /// Plays option `index` of decision `serial`. A click made for an earlier decision is ignored.
    Choose {
        serial: u64,
        index: usize,
    },
    /// Plays option `index` of decision `serial` after its warning (an Event that would do nothing), which a
    /// plain `Choose` of it shows first.
    PlayAnyway {
        serial: u64,
        index: usize,
    },
    /// Closes the warning and plays nothing.
    DontPlay,
    /// Puts the cards of the put-back row of decision `serial` back in `order`, left first.
    Arrange {
        serial: u64,
        order: Vec<Uid>,
    },
    /// The put-back card `dragged` was dragged to the place of `onto`, during decision `serial`.
    DropPutBack {
        serial: u64,
        dragged: Uid,
        onto: Uid,
    },
    /// Selects `uid`'s card, and its moves fill the spot.
    Select(Uid),
    /// Asks the board to ask about `uid`'s card's effects once more this turn, though using them
    /// again would change nothing (ruling R73).
    AskAgain(Uid),
    /// Shows a face-up card that has no uid (a trash card, a face-up Life card, a card of the
    /// AI's hand I know) in the panel, with no moves.
    Show(Pointed),
    /// Empties the panel's card.
    Deselect,
    /// Selects the card `uid` for my step that picks cards, or unselects it, during decision
    /// `serial` (ruling R39). A card that doesn't fit after the ones selected, or one more than
    /// the step takes, isn't selected. In a step that takes one card, in the pop-up window, a
    /// card replaces the one selected.
    TogglePick {
        serial: u64,
        uid: Uid,
    },
    /// Sends `picks`, the cards selected for my step that picks several, during decision
    /// `serial`.
    ChooseMany {
        serial: u64,
        picks: Vec<Uid>,
    },
    /// Declares `attacker`'s attack on `target`, both moves in one, during decision `serial`.
    Attack {
        serial: u64,
        attacker: Uid,
        target: Uid,
    },
    /// Gives `count` DON!! to `target`'s card, during decision `serial`.
    GiveDon {
        serial: u64,
        target: Uid,
        count: u8,
    },
    /// Opens the card large (the reader), and empties the spot.
    Read(Pointed),
    /// Closes the reader.
    CloseReader,
    ToggleShowAll,
    /// Opens or closes Tools, which take the Log's place in the panel.
    ToggleTools,
    TogglePlayOnlyChoices,
    /// Switches the log between Simple and Full. No line is lost either way.
    ToggleLogDetail,
    /// Opens the trash look on a trash, or closes it with `None`.
    ShowTrash(Option<Whose>),
    /// Tucks the moment's pop-up window into its bar, for the decision being made (ruling R62).
    HidePopUp,
    /// Brings the window back from its bar.
    ShowPopUp,
    CycleSpeed,
    NextBotMove,
    OpenFlag,
    SaveFlag(String),
    CloseFlag,
    Concede,
    Rematch,
    /// Leaves a game or a replay for the start page.
    BackToStart,
    /// Leaves a replay for the list of Past games it was opened from.
    CloseReplay,
}

/// Which sides' decks were picked at random when the game was started. Only a game started now
/// knows: a saved game's file has no field for it, so a game opened from a file says none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AtRandom {
    pub mine: bool,
    pub bots: bool,
}

impl AtRandom {
    pub fn of(self, whose: Whose) -> bool {
        match whose {
            Whose::Mine => self.mine,
            Whose::Bots => self.bots,
        }
    }
}

/// What the last game left for the next screen: its panels, the bot's speed and the only-choice
/// switch.
#[derive(Default)]
pub(crate) struct Kept {
    panels: bool,
    speed: BotSpeed,
    play_only_choices: bool,
}

/// The game being played and how the screen shows it. `dirty` is set after every change, for
/// the board to redraw.
#[derive(Resource)]
pub struct Play {
    pub session: Session,
    pub setup: GameSetup,
    /// Which of `setup`'s decks were picked at random, for the labels. Play again keeps it.
    pub at_random: AtRandom,
    pub show_all: bool,
    pub play_only_choices: bool,
    pub speed: BotSpeed,
    pub selected: Option<Uid>,
    /// A face-up card with no uid that the panel shows, with no moves.
    pub shown: Option<Pointed>,
    /// The card the reader shows large, while it is open.
    pub reading: Option<Pointed>,
    pub flag_open: bool,
    /// Tools are open in the panel, in place of the log. Starts closed; New game and Play again
    /// keep it.
    pub tools_open: bool,
    /// The log shows only its key lines. Starts on.
    pub simple_log: bool,
    /// The trash the look shows, while it is open.
    pub trash: Option<Whose>,
    /// The order Zach dragged the put-back row into, and the decision it was dragged in.
    pub put_back: Option<(u64, Vec<Uid>)>,
    /// The cards Zach selected for a step that picks several, and the decision they were
    /// selected in.
    pub picked: Option<(u64, Vec<Uid>)>,
    /// The warning before an Event that would do nothing, while it stands: it belongs to one option of one
    /// decision, and any other click ends it. It is no move of the game and is never saved.
    pub warned: Option<Warned>,
    /// The decision (its serial) the pop-up window was hidden in. It lasts that decision only.
    pub popup_hidden: Option<u64>,
    /// The replay being watched, when the game on screen is a saved one (ruling R65).
    pub replay: Option<Replaying>,
    pub dirty: bool,
    /// This game's number in this run of the app, for caches that must not outlive it.
    game: u64,
}

/// The warning before an Event that would do nothing (task 9b): the click on option `index` of decision `serial`
/// that it holds back, and the words it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warned {
    pub serial: u64,
    pub index: usize,
    pub card: Uid,
    pub text: String,
}

/// A card box the pointer is on: its card, and its uid when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointed {
    pub card: CardIdx,
    pub uid: Option<Uid>,
}

impl Pointed {
    /// Whether `board` draws this card: a box of its card, with its uid when it has one.
    pub(crate) fn drawn_in(self, board: &Board) -> bool {
        board
            .boxes()
            .any(|b| b.card == self.card && self.uid.is_none_or(|u| b.uid == Some(u)))
    }
}

impl From<CardIdx> for Pointed {
    fn from(card: CardIdx) -> Pointed {
        Pointed { card, uid: None }
    }
}

/// The number the next game takes.
static NEXT_GAME: AtomicU64 = AtomicU64::new(1);

/// Which side of the table a list belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    Mine,
    Bots,
}

/// Where new games take their seeds: the `--seed` once, then the clock.
#[derive(Resource, Default)]
pub struct Seeds {
    pub first: Option<u64>,
}

impl Seeds {
    pub fn next_seed(&mut self) -> u64 {
        self.first.take().unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64)
        })
    }
}

/// Why the last start or continue failed, for the start pages.
#[derive(Resource, Default)]
pub struct StartNotice(pub Option<String>);

/// Why the last save of the game failed, for the tools menu and its "Not saved" chip. Cleared by the next save that works.
#[derive(Resource, Default)]
pub struct SaveProblem(pub Option<String>);

impl SaveProblem {
    fn record(&mut self, saved: io::Result<PathBuf>) {
        self.0 = saved.err().map(|e| {
            let problem = format!("Couldn't save this game: {e}");
            warn!("{problem}");
            problem
        });
    }
}

/// What a command or a move did to `Play`, and so what follows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Effect {
    Nothing,
    /// Only the view changed: redraw.
    View,
    /// A flag or a concession: redraw and save.
    Recorded,
    /// A move of mine: redraw, save, and drop the selection, whose card may have moved.
    Moved,
    /// A move of the bot's: redraw and save. The selection stays while its card is still drawn,
    /// so a card I selected can be reached while the bot decides (ruling R73).
    BotMoved,
}

pub(crate) fn build(app: &mut App) {
    app.init_state::<Screen>()
        .add_message::<UiCommand>()
        .init_resource::<Seeds>()
        .init_resource::<StartNotice>()
        .init_resource::<SaveProblem>()
        .add_systems(PreUpdate, apply_commands.after(PickingSystems::Last));
}

impl Play {
    fn new(session: Session, setup: GameSetup) -> Play {
        Play {
            session,
            setup,
            at_random: AtRandom::default(),
            show_all: false,
            play_only_choices: false,
            speed: BotSpeed::default(),
            selected: None,
            shown: None,
            reading: None,
            flag_open: false,
            tools_open: false,
            simple_log: true,
            trash: None,
            put_back: None,
            picked: None,
            warned: None,
            popup_hidden: None,
            replay: None,
            dirty: true,
            game: NEXT_GAME.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// Drops a card being read, or a selection, that the board doesn't draw now. With
    /// show-everything on they may name the bot's hand; once it is off, they must not stay. A move
    /// that takes the card away closes the reader the same way.
    pub(crate) fn forget_hidden(&mut self) {
        let board = self.session.board(self.show_all);
        if self.reading.is_some_and(|p| !p.drawn_in(&board)) {
            self.reading = None;
        }
        if self.shown.is_some_and(|p| !p.drawn_in(&board)) {
            self.shown = None;
        }
        if self.show_all {
            return;
        }
        if let Some(uid) = self.selected
            && board.find(uid).is_none()
        {
            self.selected = None;
        }
    }

    /// The game's end closes the trash look (ruling R46), so the final board shows whole. Zach
    /// can open it again. So does a move that opens a moment's window (ruling R61): one window
    /// at a time, and the moment is the one to answer.
    pub(crate) fn close_look(&mut self) {
        if self.trash.is_none() {
            return;
        }
        let over = matches!(self.session.waiting(), Waiting::Over(_));
        if over || self.session.board(self.show_all).popup.is_some() {
            self.trash = None;
        }
    }

    /// The put-back row's order: as Zach dragged it during this decision, else the engine's.
    pub fn put_back_order(&self, view: &ArrangeView) -> Vec<Uid> {
        match &self.put_back {
            Some((serial, order)) if *serial == self.session.serial() => order.clone(),
            _ => view.cards.iter().filter_map(|b| b.uid).collect(),
        }
    }

    /// The cards selected for this decision's step that picks several, in the order selected.
    pub fn picked(&self) -> Vec<Uid> {
        match &self.picked {
            Some((serial, picks)) if *serial == self.session.serial() => picks.clone(),
            _ => Vec::new(),
        }
    }

    /// The warning that stands now: the one for this decision. A warning of an earlier decision is none.
    pub fn warning(&self) -> Option<&Warned> {
        self.warned.as_ref().filter(|w| w.serial == self.session.serial() && !self.replaying())
    }

    /// Whether the moment's window is tucked into its bar: it was hidden in this decision.
    pub fn popup_is_hidden(&self) -> bool {
        self.popup_hidden == Some(self.session.serial())
    }

    /// Which game this is, for caches that must not outlive it. Each new game, a rematch or a
    /// continued file included, takes a new number.
    pub fn game_id(&self) -> u64 {
        self.game
    }

    /// Applies a command made during play.
    fn apply(&mut self, command: &UiCommand, library: &Library) -> Effect {
        /// A click made for an earlier decision, or after the bot took over, is ignored.
        fn moved(result: Result<(), ChooseError>) -> Effect {
            match result {
                Ok(()) => Effect::Moved,
                Err(ChooseError::Stale { .. } | ChooseError::NotMyDecision) => Effect::Nothing,
                Err(
                    e @ (ChooseError::NoSuchOption(_)
                    | ChooseError::Illegal(_)
                    | ChooseError::WrongOrder
                    | ChooseError::CantGiveDon
                    | ChooseError::CantAttack
                    | ChooseError::Picks(_)
                    | ChooseError::ReadOnly),
                ) => {
                    warn!("a click was refused: {e}");
                    Effect::Nothing
                }
            }
        }
        fn set<T: PartialEq>(field: &mut T, value: T) -> Effect {
            if *field == value {
                Effect::Nothing
            } else {
                *field = value;
                Effect::View
            }
        }
        // Any click that isn't about the warning ends it, so it never stands for a card no longer clicked.
        if self.warned.is_some()
            && matches!(
                command,
                UiCommand::Select(_)
                    | UiCommand::Deselect
                    | UiCommand::Show(_)
                    | UiCommand::Read(_)
                    | UiCommand::Attack { .. }
                    | UiCommand::GiveDon { .. }
                    | UiCommand::TogglePick { .. }
                    | UiCommand::ChooseMany { .. }
                    | UiCommand::ShowTrash(_)
                    | UiCommand::AskAgain(_)
                    | UiCommand::Concede
            )
        {
            self.warned = None;
            self.dirty = true;
        }
        if self.replaying() {
            match command {
                // Nothing in a replay plays a move, answers one, or records anything.
                UiCommand::Choose { .. }
                | UiCommand::Arrange { .. }
                | UiCommand::DropPutBack { .. }
                | UiCommand::GiveDon { .. }
                | UiCommand::Attack { .. }
                | UiCommand::TogglePick { .. }
                | UiCommand::ChooseMany { .. }
                | UiCommand::NextBotMove
                | UiCommand::Concede
                | UiCommand::PlayAnyway { .. }
                | UiCommand::DontPlay
                | UiCommand::TogglePlayOnlyChoices
                | UiCommand::AskAgain(_)
                // A flag and Play from here write new files, which `apply_commands` does: they
                // need the library. They never reach here.
                | UiCommand::SaveFlag(_)
                | UiCommand::PlayFromHere
                | UiCommand::Rematch => return Effect::Nothing,
                UiCommand::ReplayTo(k) => {
                    self.go_to(*k);
                    self.pause();
                    return Effect::View;
                }
                UiCommand::TogglePlaying => {
                    self.toggle_playing();
                    return Effect::View;
                }
                UiCommand::CycleSpeed => {
                    if let Some(replaying) = self.replay.as_mut() {
                        replaying.speed = replaying.next_speed();
                    }
                    return Effect::View;
                }
                _ => {}
            }
        }
        match command {
            UiCommand::Choose { serial, index } => {
                if let Some(effect) = self.warn_before(*serial, *index, library) {
                    return effect;
                }
                self.warned = None;
                let pick = (*serial == self.session.serial())
                    .then(|| self.session.options().get(*index).map(|o| o.action))
                    .flatten()
                    .is_some_and(|a| matches!(a, optcg_core::Action::PickDon(_)));
                let effect = moved(self.session.choose(*serial, *index));
                // A DON!! is chosen by a click and leaves a selected card selected, which may
                // be chosen too, unless the step took away its moves.
                if pick && effect == Effect::Moved {
                    let options = self.session.options();
                    if self.selected.is_some_and(|uid| options.iter().any(|o| o.card == Some(uid))) {
                        return Effect::BotMoved;
                    }
                }
                effect
            }
            UiCommand::PlayAnyway { serial, index } => {
                let held = self.warning().is_some_and(|w| (w.serial, w.index) == (*serial, *index));
                self.warned = None;
                if held {
                    moved(self.session.choose(*serial, *index))
                } else {
                    Effect::View
                }
            }
            UiCommand::DontPlay => {
                if self.warned.take().is_some() {
                    Effect::View
                } else {
                    Effect::Nothing
                }
            }
            UiCommand::Arrange { serial, order } => moved(self.session.arrange(*serial, order)),
            UiCommand::DropPutBack {
                serial,
                dragged,
                onto,
            } => {
                let view = self.session.board(false).arrange;
                match view.filter(|_| *serial == self.session.serial()) {
                    Some(view) => {
                        let order = reorder(&self.put_back_order(&view), *dragged, *onto);
                        set(&mut self.put_back, Some((*serial, order)))
                    }
                    None => Effect::Nothing,
                }
            }
            UiCommand::Attack {
                serial,
                attacker,
                target,
            } => moved(self.session.attack(*serial, *attacker, *target)),
            UiCommand::GiveDon {
                serial,
                target,
                count,
            } => moved(self.session.give_don(*serial, *target, *count).map(|_| ())),
            UiCommand::TogglePick { serial, uid } => {
                if *serial != self.session.serial() {
                    return Effect::Nothing;
                }
                let mut picked = self.picked();
                let window = self.session.board(false);
                let one = crate::popup::shown(&window)
                    .and_then(|p| p.take.as_ref())
                    .filter(|t| t.most == 1);
                if let Some(at) = picked.iter().position(|u| u == uid) {
                    picked.remove(at);
                } else if let Some(take) = one {
                    // A step that takes one card: another card replaces the one selected.
                    if !take.offered.contains(uid) {
                        return Effect::Nothing;
                    }
                    picked = vec![*uid];
                } else {
                    // A card the step stops offering after the ones selected doesn't fit, and
                    // neither does one past the most it takes: the step has ended by then.
                    picked.push(*uid);
                    if !self.session.picks_fit(&picked) {
                        return Effect::Nothing;
                    }
                }
                set(&mut self.picked, Some((*serial, picked)))
            }
            UiCommand::ChooseMany { serial, picks } => {
                moved(self.session.choose_many(*serial, picks).map(|_| ()))
            }
            UiCommand::NextBotMove => {
                if self.speed == BotSpeed::Step && self.session.bot_move() {
                    Effect::BotMoved
                } else {
                    Effect::Nothing
                }
            }
            UiCommand::SaveFlag(note) => {
                self.session.flag(note);
                self.flag_open = false;
                Effect::Recorded
            }
            UiCommand::Concede => {
                self.session.concede();
                self.close_look();
                Effect::Recorded
            }
            UiCommand::Select(uid) => {
                let was = (self.selected, self.shown.take());
                self.selected = Some(*uid);
                if was == (Some(*uid), None) {
                    Effect::Nothing
                } else {
                    Effect::View
                }
            }
            UiCommand::Show(card) => {
                let was = (self.selected.take(), self.shown.replace(*card));
                if was == (None, Some(*card)) {
                    Effect::Nothing
                } else {
                    Effect::View
                }
            }
            UiCommand::AskAgain(uid) => {
                let before = self.session.asks_again(*uid);
                self.session.ask_again(*uid);
                if self.session.asks_again(*uid) == before {
                    Effect::Nothing
                } else {
                    Effect::View
                }
            }
            UiCommand::Deselect => {
                let was = (self.selected.take(), self.shown.take());
                if was == (None, None) {
                    Effect::Nothing
                } else {
                    Effect::View
                }
            }
            UiCommand::Read(card) => {
                // The spot it was opened from empties with it.
                let was = (self.selected.take(), self.shown.take(), self.reading.replace(*card));
                if was == (None, None, Some(*card)) {
                    Effect::Nothing
                } else {
                    Effect::View
                }
            }
            UiCommand::CloseReader => set(&mut self.reading, None),
            UiCommand::ToggleShowAll => {
                self.show_all = !self.show_all;
                self.forget_hidden();
                Effect::View
            }
            UiCommand::ToggleTools => {
                self.tools_open = !self.tools_open;
                Effect::View
            }
            UiCommand::TogglePlayOnlyChoices => {
                self.play_only_choices = !self.play_only_choices;
                Effect::View
            }
            UiCommand::ToggleLogDetail => {
                self.simple_log = !self.simple_log;
                Effect::View
            }
            UiCommand::ShowTrash(whose) => set(&mut self.trash, *whose),
            UiCommand::HidePopUp => {
                // Only a moment's window has a bar, and only while no look is over it.
                // A replay with Show everything on also has the bot's windows, which hide too.
                let window = self.session.board(self.replaying() && self.show_all);
                if self.trash.is_none() && window.popup.is_some() {
                    set(&mut self.popup_hidden, Some(self.session.serial()))
                } else {
                    Effect::Nothing
                }
            }
            UiCommand::ShowPopUp => set(&mut self.popup_hidden, None),
            UiCommand::CycleSpeed => {
                self.speed = self.speed.next();
                Effect::View
            }
            UiCommand::OpenFlag => set(&mut self.flag_open, true),
            UiCommand::CloseFlag => set(&mut self.flag_open, false),
            UiCommand::Start(_)
            | UiCommand::StartWith(..)
            | UiCommand::Continue(_)
            | UiCommand::OpenReplay(_)
            | UiCommand::ReplayTo(_)
            | UiCommand::TogglePlaying
            | UiCommand::PlayFromHere
            | UiCommand::Rematch
            | UiCommand::BackToStart
            | UiCommand::CloseReplay => Effect::Nothing,
        }
    }

    /// Holds back the click on option `index` of decision `serial` when it plays an Event that would do nothing, and
    /// raises its warning instead. `None` when there is nothing to warn about and the click goes on.
    fn warn_before(&mut self, serial: u64, index: usize, library: &Library) -> Option<Effect> {
        let printed = library.printed();
        let found = self.session.event_warning(serial, index, &|def| printed.of(&def.id, def.text.as_ref()).map(|t| t.effect.clone()))?;
        let warned = Warned { serial, index, card: found.card, text: found.text };
        if self.warned.as_ref() == Some(&warned) {
            return Some(Effect::Nothing);
        }
        self.warned = Some(warned);
        Some(Effect::View)
    }

    /// Follows up an effect: the redraw flag, the save into `dir`, and the selection.
    pub(crate) fn commit(&mut self, effect: Effect, dir: &Path, problem: &mut SaveProblem) {
        match effect {
            Effect::Nothing => return,
            Effect::View => {}
            // A replay never writes a file.
            Effect::Recorded if self.replaying() => {}
            Effect::Recorded => problem.record(self.session.save(dir)),
            Effect::Moved | Effect::BotMoved => {
                if effect == Effect::Moved {
                    self.selected = None;
                    self.shown = None;
                }
                self.forget_hidden();
                self.close_look();
                if !self.replaying() {
                    problem.record(self.session.save(dir));
                }
            }
        }
        self.dirty = true;
    }
}

/// The first start time from `started` on that no file in `dir` takes: the time goes up a second
/// while the name `make` gives it is taken, so a game never takes the file of another game
/// started in the same second.
fn first_free<T, E>(
    dir: &Path,
    mut started: u64,
    mut make: impl FnMut(u64) -> Result<T, E>,
    name_of: impl Fn(&T) -> String,
) -> Result<T, E> {
    loop {
        let made = make(started)?;
        if !dir.join(name_of(&made)).exists() {
            return Ok(made);
        }
        started += 1;
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The card set a saved game was played with.
fn db_of(library: &Library, playtest: &Playtest) -> Result<Arc<CardDb>, String> {
    library.sets.for_saved(&playtest.saved.cards_version).map_err(|e| e.to_string())
}

/// A new game with the cards of `db`. Its start time names its file, so a game never takes the
/// file of another game started in the same second.
fn start(
    library: &Library,
    db: &Arc<CardDb>,
    setup: GameSetup,
    at_random: AtRandom,
) -> Result<Play, String> {
    let session = first_free(
        &library.playtests_dir,
        now_secs(),
        |started| {
            Session::start(Arc::clone(db), &setup, started)
                .map_err(|e| format!("This game can't start: {e}"))
        },
        Session::file_name,
    )?;
    Ok(Play {
        at_random,
        ..Play::new(session, setup)
    })
}

/// The replay's game cut at the move on screen and resumed, as a new game under a name no file has.
/// `flag` marks it a flag copy. It writes no file: the caller saves the session.
fn fork(library: &Library, replaying: &Replaying, flag: bool) -> Result<Session, String> {
    let session = first_free(
        &library.playtests_dir,
        now_secs(),
        |started| {
            let cut = replaying.replay.cut(replaying.at, started, flag);
            let db = db_of(library, &cut).map_err(|e| format!("Couldn't copy this game: {e}"))?;
            Session::resume(db, cut).map_err(|e| format!("Couldn't copy this game: {e}"))
        },
        Session::file_name,
    )?;
    Ok(session)
}

impl Play {
    /// Plays on from the move on screen of the open replay: a new game in a new file, with this
    /// screen's panels, log mode and bot speed. `None` when the game is over here (no problem is
    /// set), or when it can't be made or saved (the reason goes in `problem`): the replay stays.
    fn play_from_here(&self, library: &Library, problem: &mut SaveProblem) -> Option<Play> {
        let replaying = self.replay.as_ref()?;
        if !replaying.replay.can_play_from(replaying.at) {
            return None;
        }
        let made = fork(library, replaying, false)
            .and_then(|session| {
                session
                    .save(&library.playtests_dir)
                    .map(|_| session)
                    .map_err(|e| format!("Couldn't save this game: {e}"))
            });
        match made {
            Ok(session) => Some(Play {
                speed: self.speed,
                play_only_choices: self.play_only_choices,
                simple_log: self.simple_log,
                ..Play::new(session, self.setup.clone())
            }),
            Err(why) => {
                warn!("{why}");
                problem.0 = Some(why);
                None
            }
        }
    }

    /// A flag in the open replay: a copy of its game cut at the move on screen, saved in a new
    /// file with the flag. The replay stays as it was and says which file. The dialog closes.
    fn flag_copy(&mut self, note: &str, library: &Library, problem: &mut SaveProblem) {
        self.flag_open = false;
        self.dirty = true;
        let Some(replaying) = self.replay.as_mut() else {
            return;
        };
        let made = fork(library, replaying, true).and_then(|mut session| {
            session.flag(note);
            session
                .save(&library.playtests_dir)
                .map(|_| session.file_name())
                .map_err(|e| format!("Couldn't save this game: {e}"))
        });
        match made {
            Ok(name) => {
                problem.0 = None;
                replaying.notice = Some(format!("Flag saved in a new game file: {name}"));
            }
            Err(why) => {
                warn!("{why}");
                problem.0 = Some(why);
            }
        }
    }
}

fn resume(library: &Library, path: &Path) -> Result<Play, String> {
    let refused = |why: &dyn std::fmt::Display| format!("This game can't continue: {why}.");
    let playtest = Playtest::load(path).map_err(|e| refused(&e))?;
    let setup = setup_of(&playtest);
    let db = db_of(library, &playtest).map_err(|e| refused(&e))?;
    let session = Session::resume(db, playtest).map_err(|e| refused(&e))?;
    Ok(Play::new(session, setup))
}

/// A saved game opened as a replay, at its first move. Nothing here writes a file.
/// `last` is the last game's bot speed and only-choice switch, which the replay keeps unchanged.
fn open_replay(library: &Library, path: &Path, last: (BotSpeed, bool)) -> Result<Play, String> {
    let refused = |why: &dyn std::fmt::Display| format!("This game can't be replayed: {why}.");
    let playtest = Playtest::load(path).map_err(|e| refused(&e))?;
    let setup = setup_of(&playtest);
    let db = db_of(library, &playtest).map_err(|e| refused(&e))?;
    let replay = Replay::open(db, playtest).map_err(|e| refused(&e))?;
    let mut play = Play::new(replay.at(0), setup);
    (play.speed, play.play_only_choices) = last;
    play.replay = Some(Replaying::new(replay, last.0));
    Ok(play)
}

/// The setup that started a saved game: both decks, my seat, who went first and the seed.
fn setup_of(playtest: &Playtest) -> GameSetup {
    let me = playtest.me;
    let deck = |i: usize, seat: optcg_core::Seat| DeckFile {
        name: playtest.deck_names[i].clone(),
        text: playtest.saved.decks[seat.index()].clone(),
    };
    GameSetup {
        mine: deck(0, me),
        bots: deck(1, me.other()),
        me,
        first: if playtest.saved.first == me {
            First::Me
        } else {
            First::Bot
        },
        seed: playtest.saved.seed,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_commands(
    mut reader: MessageReader<UiCommand>,
    mut commands: Commands,
    mut play: Option<ResMut<Play>>,
    library: Res<Library>,
    mut seeds: ResMut<Seeds>,
    mut notice: ResMut<StartNotice>,
    mut save_problem: ResMut<SaveProblem>,
    mut wait: ResMut<Wait>,
    mut screen: ResMut<NextState<Screen>>,
    // The tools menu and the Log, the bot's speed and the only-choice switch, as the last game
    // left them, while a start page shows.
    mut kept: Local<Kept>,
) {
    // Once a command replaces the game, the rest of this frame's commands were made for the
    // screen before it.
    let mut replaced = false;
    let commands_now: Vec<&UiCommand> = reader.read().collect();
    // Several moves of a replay in one frame show only the last.
    let last_replay_to = commands_now
        .iter()
        .rposition(|c| matches!(c, UiCommand::ReplayTo(_)));
    for (i, command) in commands_now.into_iter().enumerate() {
        if replaced || (matches!(command, UiCommand::ReplayTo(_)) && last_replay_to != Some(i)) {
            continue;
        }
        let begun = match command {
            UiCommand::Start(setup) => {
                Some(start(&library, &library.db, setup.clone(), AtRandom::default()))
            }
            UiCommand::StartWith(setup, at_random) => {
                Some(start(&library, &library.db, setup.clone(), *at_random))
            }
            UiCommand::Continue(path) => Some(resume(&library, path)),
            UiCommand::OpenReplay(path) => {
                let last = play
                    .as_deref()
                    .map_or((kept.speed, kept.play_only_choices), |old| {
                        (old.speed, old.play_only_choices)
                    });
                Some(open_replay(&library, path, last))
            }
            UiCommand::PlayFromHere => play
                .as_deref()
                .and_then(|old| old.play_from_here(&library, &mut save_problem))
                .map(Ok),
            UiCommand::SaveFlag(note) if play.as_deref().is_some_and(|p| p.replaying()) => {
                if let Some(play) = play.as_deref_mut() {
                    play.flag_copy(note, &library, &mut save_problem);
                }
                None
            }
            UiCommand::Rematch => play.as_deref().filter(|old| !old.replaying()).map(|old| {
                let setup = GameSetup {
                    seed: seeds.next_seed(),
                    ..old.setup.clone()
                };
                // The Playing screen doesn't show `StartNotice`, so the log says it too.
                db_of(&library, old.session.playtest())
                    .and_then(|db| start(&library, &db, setup, old.at_random))
                    .map(|new| Play {
                        speed: old.speed,
                        play_only_choices: old.play_only_choices,
                        simple_log: old.simple_log,
                        ..new
                    })
                    .inspect_err(|why| warn!("{why}"))
            }),
            UiCommand::BackToStart | UiCommand::CloseReplay => {
                if let Some(play) = play.as_deref() {
                    *kept = Kept {
                        panels: play.tools_open,
                        speed: play.speed,
                        play_only_choices: play.play_only_choices,
                    };
                }
                commands.remove_resource::<Play>();
                screen.set(if matches!(command, UiCommand::CloseReplay) { Screen::PastGames } else { Screen::Start });
                replaced = true;
                None
            }
            _ => {
                if let Some(play) = play.as_deref_mut() {
                    let effect = play.apply(command, &library);
                    play.commit(effect, &library.playtests_dir, &mut save_problem);
                }
                None
            }
        };
        match begun {
            Some(Ok(mut new)) => {
                // The panels keep their value across a new game and Play again (ruling R57).
                new.tools_open = play.as_deref().map_or(kept.panels, |old| old.tools_open);
                if new.replaying() {
                    // The last game's save error is not this replay's.
                    save_problem.0 = None;
                }
                new.commit(Effect::Recorded, &library.playtests_dir, &mut save_problem);
                commands.insert_resource(new);
                *wait = Wait::default();
                notice.0 = None;
                // A rematch sets Playing while already Playing. `set` runs the transition anyway
                // (OnExit despawns the old board); `set_if_different` would keep the old board.
                screen.set(Screen::Playing);
                replaced = true;
            }
            Some(Err(why)) => notice.0 = Some(why),
            None => {}
        }
    }
}
