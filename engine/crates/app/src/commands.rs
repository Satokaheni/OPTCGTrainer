//! What the screens ask for, as `UiCommand` messages, and the game they act on, `Play`.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::picking::PickingSystems;
use bevy::prelude::*;
use optcg_cards::CardIdx;
use optcg_core::Uid;
use optcg_play::board::ArrangeView;
use optcg_play::decks::DeckFile;
use optcg_play::playtest::Playtest;
use optcg_play::session::{ChooseError, First, GameSetup, Session, Waiting};

use crate::arrange::reorder;
use crate::driver::{BotSpeed, Wait};
use crate::{Library, Screen};

#[derive(Message, Clone, Debug, PartialEq)]
pub enum UiCommand {
    Start(GameSetup),
    Continue(PathBuf),
    /// Plays option `index` of decision `serial`. A click made for an earlier decision is ignored.
    Choose {
        serial: u64,
        index: usize,
    },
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
    /// Opens the menu of `uid`'s card, and shows the card in the Card section.
    Select(Uid),
    /// Closes the open card menu.
    Deselect,
    /// Selects the card `uid` for my step that picks several cards, or unselects it, during
    /// decision `serial` (ruling R39). A card that doesn't fit after the ones selected, or one
    /// more than the step takes, isn't selected.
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
    /// Gives `count` DON!! to `target`'s card, during decision `serial`.
    GiveDon {
        serial: u64,
        target: Uid,
        count: u8,
    },
    /// The box the Card section shows. It never redraws the board.
    Hover(Option<Pointed>),
    ToggleShowAll,
    TogglePlayOnlyChoices,
    /// Switches the log between Simple and Full. No line is lost either way.
    ToggleLogDetail,
    /// Opens the trash viewer on a trash, or closes it with `None`.
    ShowTrash(Option<Whose>),
    CycleSpeed,
    NextBotMove,
    OpenFlag,
    SaveFlag(String),
    CloseFlag,
    Concede,
    Rematch,
    BackToStart,
}

/// The game being played and how the screen shows it. `dirty` is set after every change, for
/// the board to redraw.
#[derive(Resource)]
pub struct Play {
    pub session: Session,
    pub setup: GameSetup,
    pub show_all: bool,
    pub play_only_choices: bool,
    pub speed: BotSpeed,
    pub selected: Option<Uid>,
    pub hovered: Option<Pointed>,
    pub flag_open: bool,
    /// The log shows only its key lines. Starts on.
    pub simple_log: bool,
    /// The trash the viewer shows, while it is open.
    pub trash: Option<Whose>,
    /// The order Zach dragged the put-back row into, and the decision it was dragged in.
    pub put_back: Option<(u64, Vec<Uid>)>,
    /// The cards Zach selected for a step that picks several, and the decision they were
    /// selected in.
    pub picked: Option<(u64, Vec<Uid>)>,
    pub dirty: bool,
    /// This game's number in this run of the app, for caches that must not outlive it.
    game: u64,
}

/// A card box the pointer is on: its card, and its uid when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointed {
    pub card: CardIdx,
    pub uid: Option<Uid>,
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

/// Why the last start or continue failed, for the start screen.
#[derive(Resource, Default)]
pub struct StartNotice(pub Option<String>);

/// Why the last save of the game failed, for the top bar. Cleared by the next save that works.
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
    /// A move: redraw, save, and drop the selection, whose card may have moved.
    Moved,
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
            show_all: false,
            play_only_choices: false,
            speed: BotSpeed::default(),
            selected: None,
            hovered: None,
            flag_open: false,
            simple_log: true,
            trash: None,
            put_back: None,
            picked: None,
            dirty: true,
            game: NEXT_GAME.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// Drops a hover or a selection that names a card Zach can't see now. With show-everything
    /// on they may name the bot's hand; once it is off, they must not stay.
    fn forget_hidden(&mut self) {
        if self.show_all {
            return;
        }
        let board = self.session.board(false);
        if let Some(p) = self.hovered
            && !board
                .boxes()
                .any(|b| b.card == p.card && p.uid.is_none_or(|u| b.uid == Some(u)))
        {
            self.hovered = None;
        }
        if let Some(uid) = self.selected
            && board.find(uid).is_none()
        {
            self.selected = None;
        }
    }

    /// The game's end closes the trash viewer (ruling R46), so the final board shows whole. Zach
    /// can open it again.
    fn close_at_game_over(&mut self) {
        if matches!(self.session.waiting(), Waiting::Over(_)) {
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

    /// Which game this is, for caches that must not outlive it. Each new game, a rematch or a
    /// continued file included, takes a new number.
    pub fn game_id(&self) -> u64 {
        self.game
    }

    /// Applies a command made during play.
    fn apply(&mut self, command: &UiCommand) -> Effect {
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
                    | ChooseError::Picks(_)),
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
        match command {
            UiCommand::Choose { serial, index } => moved(self.session.choose(*serial, *index)),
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
                if let Some(at) = picked.iter().position(|u| u == uid) {
                    picked.remove(at);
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
                    Effect::Moved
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
                self.close_at_game_over();
                Effect::Recorded
            }
            UiCommand::Select(uid) => {
                let effect = set(&mut self.selected, Some(*uid));
                if effect == Effect::View {
                    // The Card section shows the card just selected.
                    self.hovered = None;
                }
                effect
            }
            UiCommand::Deselect => set(&mut self.selected, None),
            UiCommand::Hover(card) => {
                self.hovered = *card;
                Effect::Nothing
            }
            UiCommand::ToggleShowAll => {
                self.show_all = !self.show_all;
                self.forget_hidden();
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
            UiCommand::CycleSpeed => {
                self.speed = self.speed.next();
                Effect::View
            }
            UiCommand::OpenFlag => set(&mut self.flag_open, true),
            UiCommand::CloseFlag => set(&mut self.flag_open, false),
            UiCommand::Start(_)
            | UiCommand::Continue(_)
            | UiCommand::Rematch
            | UiCommand::BackToStart => Effect::Nothing,
        }
    }

    /// Follows up an effect: the redraw flag, the save into `dir`, and the selection.
    pub(crate) fn commit(&mut self, effect: Effect, dir: &Path, problem: &mut SaveProblem) {
        match effect {
            Effect::Nothing => return,
            Effect::View => {}
            Effect::Recorded => problem.record(self.session.save(dir)),
            Effect::Moved => {
                self.selected = None;
                self.forget_hidden();
                self.close_at_game_over();
                problem.record(self.session.save(dir));
            }
        }
        self.dirty = true;
    }
}

/// A new game. Its start time names its file, so a game never takes the file of another game
/// started in the same second.
fn start(library: &Library, setup: GameSetup) -> Result<Play, String> {
    let mut started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    loop {
        let session = Session::start(Arc::clone(&library.db), &setup, started)
            .map_err(|e| format!("This game can't start: {e}"))?;
        if !library.playtests_dir.join(session.file_name()).exists() {
            return Ok(Play::new(session, setup));
        }
        started += 1;
    }
}

fn resume(library: &Library, path: &Path) -> Result<Play, String> {
    let refused = |why: &dyn std::fmt::Display| format!("This game can't continue: {why}.");
    let playtest = Playtest::load(path).map_err(|e| refused(&e))?;
    let setup = setup_of(&playtest);
    let session = Session::resume(Arc::clone(&library.db), playtest).map_err(|e| refused(&e))?;
    Ok(Play::new(session, setup))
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
) {
    // Once a command replaces the game, the rest of this frame's commands were made for the
    // screen before it.
    let mut replaced = false;
    for command in reader.read() {
        if replaced {
            continue;
        }
        let begun = match command {
            UiCommand::Start(setup) => Some(start(&library, setup.clone())),
            UiCommand::Continue(path) => Some(resume(&library, path)),
            UiCommand::Rematch => play.as_deref().map(|old| {
                let setup = GameSetup {
                    seed: seeds.next_seed(),
                    ..old.setup.clone()
                };
                // The Playing screen doesn't show `StartNotice`, so the log says it too.
                start(&library, setup)
                    .map(|new| Play {
                        speed: old.speed,
                        play_only_choices: old.play_only_choices,
                        simple_log: old.simple_log,
                        ..new
                    })
                    .inspect_err(|why| warn!("{why}"))
            }),
            UiCommand::BackToStart => {
                commands.remove_resource::<Play>();
                screen.set(Screen::Start);
                replaced = true;
                None
            }
            _ => {
                if let Some(play) = play.as_deref_mut() {
                    let effect = play.apply(command);
                    play.commit(effect, &library.playtests_dir, &mut save_problem);
                }
                None
            }
        };
        match begun {
            Some(Ok(mut new)) => {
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
