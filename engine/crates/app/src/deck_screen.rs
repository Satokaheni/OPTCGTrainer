//! The deck builder: the **Deck Builder** button of the start page opens the list of every deck, and
//! a deck opens in the builder. The deck is across the top, and the card list below it. The list
//! never holds a card the Leader may not use, the filter buttons narrow it, and the badge in the
//! top bar says whether the deck is legal. Each problem points at its card, and a card the engine
//! can't play yet carries a ribbon and can still be added.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bevy::clipboard::{Clipboard, ClipboardError};
use bevy::ecs::system::SystemParam;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::{PointerId, PointerLocation};
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextFilter, TextCursorStyle, TextEdit};
use bevy::ui_widgets::{Activate, Button, ScrollArea, TextInput, observe};
use optcg_cards::{CardDb, CardIdx, CardKind, DeckFormat, DeckList, banned, fits_leader, idle_under, problems};
use optcg_play::decks::{
    Held, How, Listed, Origin, Check, Run, SaveDeckError, Unsaved, deck_choices, deck_text, delete_deck_keeping, list_text, discard_unsaved, listed_decks,
    deleted_names, nearest_name, notes_of, offered_unsaved, read_bytes, read_list, save_deck_from, tidy_unsaved, unreadable_unsaved,
    unsaved_bytes,
};

use crate::arrow::ArrowHead;
use crate::art::CardArt;
use crate::card_grid::{self, Cell, GridView, LastClick, Ribbon, Role, SteppersOn, card_h};
use crate::deck_edit::{self, History};
use crate::deck_find::{
    self, ATTRIBUTES, BLOCKS, COLORS, COUNTERS, Catalog, Ctx, Filters, Group, Keyword, POWERS, Sort, block_label,
    color_word, flip, grouped, kind_word, plain, works,
};
use crate::printed_text::Printed;
use crate::picks::StartForm;
use crate::style::{self, Look};
use crate::{Library, Screen};

/// The three text boxes of the screen.
type TextBoxes = Or<(With<SearchBox>, With<NameBox>, With<FindBox>)>;
type OnlyName = (With<NameBox>, Without<SearchBox>, Without<FindBox>);
type OnlySearch = (With<SearchBox>, Without<NameBox>, Without<FindBox>);
type OnlyFind = (With<FindBox>, Without<NameBox>, Without<SearchBox>);
type ScreenParts = Or<(With<DeckRoot>, With<Overlay>)>;

/// The cards of a deck besides its Leader.
pub const DECK_SIZE: u32 = 50;
/// A card in the deck's rows, in points.
const DECK_CELL: f32 = 60.0;
const LEADER_CELL: f32 = 64.0;
/// A Leader's small picture in the list of decks.
const THUMB: f32 = 34.0;
/// The height of the deck's area at the top, in points.
const DECK_AREA: f32 = 224.0;
/// The width of the Leader's block and of the cost bars beside the deck's rows.
const LEADER_BLOCK: f32 = 210.0;
const BARS_BLOCK: f32 = 300.0;
/// The most chips a panel lists at once. A search box narrows the rest.
const MOST_CHIPS: usize = 120;
/// The width of the deck's name in the list of decks, so its columns line up.
const NAME_COLUMN: f32 = 260.0;
/// The height of one line of problems in the band, in points.
const PROBLEM_LINE: f32 = 20.0;
/// The most offers of unsaved changes the list of decks shows.
const MOST_OFFERS: usize = 5;

/// The deck being built. `saved` is true while it is what is on disk, or nothing has been changed
/// yet.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckDraft {
    pub name: String,
    pub list: DeckList,
    /// The `//` lines of the deck's file, which a save writes back at the top.
    pub notes: Vec<String>,
    pub saved: bool,
}

/// What a click, a key or the screenshot flags ask of the deck screen.
#[derive(Message, Clone, Debug, PartialEq)]
pub enum DeckCommand {
    /// A new deck, or the deck of this name: one of mine, else a training deck, as a copy.
    Open(Option<String>),
    /// A deck of the sim's own folder, as a copy.
    OpenSim(String),
    /// The training deck of this name, as a copy, even when a deck of mine has the same name.
    OpenTraining(String),
    /// Opens the unsaved changes in this file (its `Unsaved.id`) that a run that ended left behind.
    OpenUnsaved(String),
    /// Moves those unsaved changes to `decks/mine/deleted/`.
    ThrowAwayUnsaved(String),
    /// Lists the lines of the open deck that weren't read.
    ShowUnread,
    /// Empties the small search box of a panel.
    ClearFind,
    SetLeader(CardIdx),
    ClearLeader,
    /// One more copy, never past the limit of copies.
    Add(CardIdx),
    /// Up to 4 copies, or 4 more of a card that allows any number.
    AddMany(CardIdx),
    /// One copy out.
    Remove(CardIdx),
    /// Every copy out.
    RemoveAll(CardIdx),
    /// The Leader and every card out. Undo brings them back.
    Clear,
    /// Takes back the last change to the deck.
    Undo,
    /// Takes out the cards the Leader can't use.
    TakeOut,
    SetFormat(DeckFormat),
    Save,
    /// Saves under the name in the box and keeps the deck it was opened as.
    SaveAsCopy,
    Paste,
    /// Pastes this text as the clipboard would, for the screenshot flags: they never touch the
    /// clipboard.
    PasteText(String),
    /// A paste key with a text box in focus: the deck takes the clipboard only when it holds
    /// several lines, which no box can take.
    PasteLines,
    Copy,
    Delete,
    /// Back one step: the large view, a question, the deck, the list, the screen.
    Close,
    /// Reads a card large.
    Read(CardIdx),
    /// Yes to the question asked.
    Yes,
    /// No to the question asked.
    No,
    /// Types this in the search box, for the screenshot flags.
    Search(String),
    /// Takes off the filters the person set, and the words in the search box.
    ClearFilters,
    /// Shows the − and + on every card of the deck, for the screenshot flags.
    ShowSteppers,
    /// Opens the panel of a filter button, for the screenshot flags.
    OpenPanel(Group),
    /// Turns Show banned on, for the screenshot flags.
    ShowBanned,
}

/// Where decks are: the project's folder (with `decks/` in it), and the sim's own deck folder,
/// which is only read.
#[derive(Resource, Clone, Debug)]
pub struct DeckFolders {
    pub root: PathBuf,
    pub sim: Option<PathBuf>,
}

impl DeckFolders {
    pub fn for_root(root: PathBuf) -> DeckFolders {
        let sim = std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join("Library/Application Support/com.Batsu.OPTCGSim"));
        DeckFolders { root, sim }
    }
}

impl Default for DeckFolders {
    fn default() -> Self {
        DeckFolders::for_root(optcg_cards::repo_path(""))
    }
}

/// Present in a screenshot run: nothing of the deck screen writes a file, or moves one.
#[derive(Resource)]
pub struct NoWrites;

/// A stand-in for the Mac's clipboard: when the app has one, Copy list and Paste list use it, and
/// the system clipboard stays as it is. Tests have one.
#[derive(Resource, Default)]
pub struct ListPad(pub Option<String>);

/// Where Copy list and Paste list go: the stand-in when there is one, else the system clipboard.
#[derive(SystemParam)]
struct Pad<'w> {
    stand_in: Option<ResMut<'w, ListPad>>,
    system: Option<ResMut<'w, Clipboard>>,
}

impl Pad<'_> {
    fn put(&mut self, text: String) -> Result<(), String> {
        if let Some(pad) = self.stand_in.as_deref_mut() {
            pad.0 = Some(text);
            return Ok(());
        }
        let clipboard = self.system.as_deref_mut().ok_or("there is no clipboard")?;
        clipboard.set_text(text).map_err(|e| e.to_string())
    }

    /// The text on the clipboard, or in one plain line why there is none.
    fn take(&mut self) -> Result<String, String> {
        if let Some(pad) = self.stand_in.as_deref() {
            return clipboard_text(pad.0.clone().map(Ok));
        }
        let clipboard = self.system.as_deref_mut().ok_or("there is no clipboard.")?;
        clipboard_text(clipboard.fetch_text().poll_result())
    }
}

/// What a read of the clipboard gives: its text, or one plain line on why there is none. An empty
/// clipboard, one with a picture on it and one that refuses all end the same way.
fn clipboard_text(read: Option<Result<String, ClipboardError>>) -> Result<String, String> {
    match read {
        Some(Ok(text)) if !text.is_empty() => Ok(text),
        None | Some(Ok(_) | Err(ClipboardError::ContentNotAvailable)) => Err("the clipboard has no text.".to_owned()),
        Some(Err(e)) => Err(format!("the clipboard can't be read ({e}).")),
    }
}

/// The cards a problem is about, which the deck rows mark while the problem is hovered or clicked.
#[derive(Resource, Default, Debug)]
pub struct Marked {
    pub hover: Vec<String>,
    pub pinned: Vec<String>,
}

impl Marked {
    fn has(&self, id: &str) -> bool {
        self.hover.iter().chain(&self.pinned).any(|m| m == id)
    }
}

/// A problem in the band under the top bar, with the ids of the cards it is about.
#[derive(Component)]
pub struct ProblemChip {
    pub cards: Vec<String>,
}

#[derive(Component)]
pub struct SearchBox;

#[derive(Component)]
struct SearchHint;

#[derive(Component)]
pub struct NameBox;

/// The small search box of the Archetype and Set panels.
#[derive(Component)]
pub struct FindBox;

/// The node that holds the small search box, shown while one of those panels is open.
#[derive(Component)]
struct FindWrap;

/// A filter button of the row above the list.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct FilterButton(pub Group);

/// The open panel of chips.
#[derive(Component)]
pub struct FilterPanel;

/// A panel or menu that opens under its button: its greatest height is what is left of the
/// window below the button, up to this many points.
#[derive(Component)]
struct FitBox(f32);

/// The large view of a card.
#[derive(Component)]
pub struct DeckReader(pub CardIdx);

/// The band of problems, which scrolls when there are more chips than two lines hold.
#[derive(Component)]
pub struct ProblemBand;

/// The words at the end of the band that count the problems below its two lines: "and 5 more".
#[derive(Component)]
pub struct MoreProblems;

/// The question the screen is asking.
#[derive(Component)]
pub struct DeckDialog;

#[derive(Component)]
struct DeckRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Pane {
    List,
    Builder,
}

/// A part of the screen that is drawn again when the deck or the screen's state changes.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Region {
    List,
    Top,
    Band,
    /// The line above the search box.
    Counts,
    /// How many cards the list shows.
    Found,
    Sort,
    Chips,
    Leader,
    Rows,
    Bars,
}

#[derive(Component)]
struct Overlay;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    List,
    Builder,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Menu {
    Format,
    Sort,
}

/// How a deck is saved under the name in the box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SaveKind {
    /// The deck that was opened is renamed when the name changed, and replaced when it didn't.
    Save,
    /// A new deck: the one that was opened stays as it is.
    Copy,
}

#[derive(Clone, Debug, PartialEq)]
enum Dialog {
    /// A pasted list, and the lines of it that weren't read. `replaces` when the deck isn't empty
    /// and the pasted cards wait for a yes.
    Pasted { list: DeckList, unread: Vec<String>, replaces: bool },
    /// The lines of a deck file of the sim that weren't read.
    Unread(Vec<String>),
    /// The deck of this name, the names its file and its unsaved changes (when there are any) will
    /// have in `deleted/`.
    Delete { name: String, file_as: String, unsaved_as: Option<String> },
    Leave,
    Overwrite(String, SaveKind),
    /// The file of this deck isn't what the deck was read from: Replace it, or save a copy under
    /// the name that was asked for.
    Changed { file: String, name: String, kind: SaveKind, taken: bool },
    Say(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Source {
    Mine,
    Training,
    Sim,
}

#[derive(Clone, Debug)]
struct Entry {
    name: String,
    source: Source,
    list: DeckList,
    refusal: Option<String>,
    /// The lines of the file that weren't read.
    unread: Vec<String>,
    /// What the file held when the list was read.
    bytes: Vec<u8>,
    /// The `//` lines of the file.
    notes: Vec<String>,
}

/// What the screen shows and asks, apart from the deck itself.
#[derive(Resource)]
pub struct DeckUi {
    view: View,
    entries: Vec<Entry>,
    filters: Filters,
    dialog: Option<Dialog>,
    reader: Option<CardIdx>,
    menu: Option<Menu>,
    /// The panel of chips that is open, and the words typed in its small search box.
    panel: Option<Group>,
    find: String,
    /// What the app last read from the deck's file or wrote into it: the deck of mine on disk that
    /// this deck came from or was saved as.
    held: Option<Held>,
    /// The lines of the open deck's file that weren't read: a line stays until the deck is saved.
    unread: Vec<String>,
    notice: Option<String>,
    catalog: Catalog,
    key: Option<(Option<CardIdx>, DeckFormat, Filters)>,
    counts: HashMap<CardIdx, u8>,
    /// The deck as the file holds it, and its name: Undo back to it is a deck with nothing to save.
    disk: (String, DeckList),
    history: History,
    /// The Leader the filters were set for. A new Leader sets them again.
    filtered_for: Option<Option<CardIdx>>,
    /// The printed text of the cards, read when the screen opens.
    printed: Printed,
    /// The name box and the search box take the deck's name and the filters' text.
    push_fields: bool,
    /// The name box takes the deck's name alone: a name the app offers in place of one it refuses.
    push_name: bool,
    push_search: Option<String>,
    push_find: bool,
    focus_search: bool,
    /// Unsaved changes that runs which ended left in `decks/mine/.unsaved/`, newest first, offered
    /// at the top of the list of decks.
    offers: Vec<Unsaved>,
    /// The list of decks reads the offers again the next time it shows.
    offers_stale: bool,
    /// Unsaved files that can't be read, with why.
    unreadable: Vec<(String, String)>,
    /// This run's claim on `.unsaved/`, made when the first unsaved change is kept, and the file of
    /// the open deck in it.
    run: Option<(PathBuf, Run)>,
    slot: Option<u64>,
    /// The bytes this run last wrote for the open deck, and the bytes that failed to be written.
    unsaved_last: Option<Vec<u8>>,
    unsaved_failed: Option<Vec<u8>>,
    unsaved_error: Option<String>,
    /// How far the open panel was scrolled, so a click on a chip draws it again in the same place.
    panel_scroll: f32,
    /// The decks of mine renamed since the screen opened, old name first: Play vs AI keeps a
    /// pick on a deck that was renamed.
    renames: Vec<(String, String)>,
}

impl Default for DeckUi {
    fn default() -> Self {
        DeckUi {
            view: View::List,
            entries: Vec::new(),
            filters: Filters::default(),
            dialog: None,
            reader: None,
            menu: None,
            panel: None,
            find: String::new(),
            held: None,
            unread: Vec::new(),
            notice: None,
            catalog: Catalog::default(),
            key: None,
            counts: HashMap::new(),
            disk: (String::new(), DeckList::default()),
            history: History::default(),
            filtered_for: None,
            printed: Printed::default(),
            push_fields: false,
            push_name: false,
            push_search: None,
            push_find: false,
            focus_search: false,
            offers: Vec::new(),
            offers_stale: true,
            unreadable: Vec::new(),
            run: None,
            slot: None,
            unsaved_last: None,
            unsaved_failed: None,
            unsaved_error: None,
            panel_scroll: 0.0,
            renames: Vec::new(),
        }
    }
}

impl DeckUi {
    /// The name of the deck of mine on disk that the open deck came from or was saved as.
    fn opened_as(&self) -> Option<&str> {
        self.held.as_ref().map(|h| h.name.as_str())
    }
}

pub struct DeckPlugin;

impl Plugin for DeckPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DeckCommand>()
            .init_resource::<DeckFolders>()
            .init_resource::<DeckDraft>()
            .init_resource::<DeckUi>()
            .init_resource::<Marked>()
            .init_resource::<GridView>()
            .init_resource::<SteppersOn>()
            .init_resource::<LastClick>()
            .add_systems(OnEnter(Screen::Decks), enter)
            .add_systems(OnExit(Screen::Decks), exit)
            .add_systems(
                Update,
                (
                    remember_panel_scroll,
                    apply,
                    keys,
                    blur_on_click,
                    sync_fields,
                    sync_catalog,
                    keep_unsaved,
                    track_hover,
                    redraw,
                    restore_panel_scroll,
                    sync_view,
                    card_grid::sync_grid,
                    card_grid::fill_pictures,
                    card_grid::show_steppers,
                )
                    .chain()
                    .run_if(in_state(Screen::Decks)),
            )
            .add_systems(PostUpdate, (limit_boxes, count_hidden_problems).after(bevy::ui::UiSystems::Layout));
    }
}

// ---------------------------------------------------------------------------------------------
// What the deck's numbers say.

/// How many of each kind, each cost and each counter the deck has, its Leader not counted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    /// Characters, Events and Stages.
    pub kinds: [u32; 3],
    /// Cost 0 to 9, and 10 or more.
    pub cost: [u32; 11],
    /// +1000, +2000 and none.
    pub counter: [u32; 3],
}

pub fn totals(list: &DeckList, db: &CardDb) -> Totals {
    let mut t = Totals::default();
    for (id, n) in &list.cards {
        let Some(idx) = db.idx(id) else { continue };
        let def = db.def(idx);
        let n = u32::from(*n);
        match def.kind {
            CardKind::Character => t.kinds[0] += n,
            CardKind::Event => t.kinds[1] += n,
            CardKind::Stage => t.kinds[2] += n,
            CardKind::Leader => continue,
        }
        t.cost[def.cost.clamp(0, 10) as usize] += n;
        t.counter[match def.counter {
            1000 => 0,
            2000 => 1,
            _ => 2,
        }] += n;
    }
    t
}

/// The ids of the deck's cards that a problem is about: the card numbers it names.
pub fn problem_cards(problem: &str, list: &DeckList) -> Vec<String> {
    list.leader
        .iter()
        .chain(list.cards.iter().map(|(id, _)| id))
        .filter(|id| problem.contains(&format!("({id})")) || problem.starts_with(id.as_str()))
        .cloned()
        .collect()
}

/// The cards of the deck the engine can't play yet, Leader included, each with its copies.
pub fn unplayable(list: &DeckList, db: &CardDb) -> Vec<(CardIdx, u8)> {
    let leader = list.leader.iter().map(|id| (id, 1u8));
    leader
        .chain(list.cards.iter().map(|(id, n)| (id, *n)))
        .filter_map(|(id, n)| db.idx(id).map(|i| (i, n)))
        .filter(|(i, n)| *n > 0 && !works(db.def(*i)))
        .collect()
}

fn count_of(list: &DeckList) -> u32 {
    list.cards.iter().map(|(_, n)| u32::from(*n)).sum()
}

/// The one line that says what is wrong with a deck, the first problem and how many more, or that
/// cards can't be played yet.
fn status_of(list: &DeckList, db: &CardDb) -> Option<String> {
    let found = problems(list, db);
    match found.split_first() {
        Some((first, [])) => Some(first.clone()),
        Some((first, rest)) => Some(format!("{first} and {} more", rest.len())),
        None => {
            let bad = unplayable(list, db);
            let distinct = list.cards.len() + usize::from(list.leader.is_some());
            (!bad.is_empty()).then(|| format!("{} of {distinct} different cards can't be played yet", bad.len()))
        }
    }
}

/// The words of the line under the top bar when the deck can't be played yet.
fn unplayable_line(bad: &[(CardIdx, u8)], db: &CardDb) -> String {
    let cards: u32 = bad.iter().map(|(_, n)| u32::from(*n)).sum();
    let mut names: Vec<&str> = Vec::new();
    for (i, _) in bad {
        let name = db.def(*i).name.as_str();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let shown = names.iter().take(3).copied().collect::<Vec<_>>().join(", ");
    let more = if names.len() > 3 { ", ..." } else { "" };
    let verb = if cards == 1 { "card doesn't" } else { "cards don't" };
    format!("Can't be played yet: {cards} {verb} work ({shown}{more})")
}

/// The words of the line that says cards don't fit the Leader.
fn misfit_line(copies: u32) -> String {
    if copies == 1 { "1 card doesn't fit this Leader".to_owned() } else { format!("{copies} cards don't fit this Leader") }
}

// ---------------------------------------------------------------------------------------------
// Decks on disk.

fn stem(path: &Path) -> String {
    path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

fn entry_of(listed: Listed) -> Entry {
    let Listed { choice, bytes, unread } = listed;
    Entry {
        source: match choice.origin {
            Origin::Mine => Source::Mine,
            Origin::Training => Source::Training,
        },
        name: choice.file.name,
        list: choice.list,
        refusal: choice.refusal,
        unread: unread.into_iter().map(|(_, line)| line).collect(),
        notes: notes_of(&bytes),
        bytes,
    }
}

/// Every deck: mine, the training decks, then the sim's own, each by name. The sim's folder is only
/// read, and a missing one has no decks.
fn read_entries(folders: &DeckFolders, db: &CardDb) -> Vec<Entry> {
    let mut entries: Vec<Entry> = listed_decks(&folders.root.join("decks"), db).into_iter().map(entry_of).collect();
    let mut files: Vec<PathBuf> = folders
        .sim
        .iter()
        .filter_map(|dir| std::fs::read_dir(dir).ok())
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt") && p.is_file())
        .collect();
    files.sort_by_key(|p| stem(p));
    for path in files {
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let (list, unread) = read_bytes(&bytes, db);
        entries.push(Entry {
            name: stem(&path),
            source: Source::Sim,
            refusal: status_of(&list, db),
            list,
            unread: unread.into_iter().map(|(_, line)| line).collect(),
            notes: notes_of(&bytes),
            bytes: Vec::new(),
        });
    }
    entries
}

/// Reads the decks and, while the list shows, the offers of unsaved work. Unsaved files that hold
/// nothing the deck's file doesn't are taken away, unless `read_only`.
fn refresh(ui: &mut DeckUi, folders: &DeckFolders, db: &CardDb, read_only: bool) {
    ui.entries = read_entries(folders, db);
    if ui.view == View::List {
        read_offers(ui, folders, db, read_only);
    } else {
        ui.offers_stale = true;
    }
}

fn read_offers(ui: &mut DeckUi, folders: &DeckFolders, db: &CardDb, read_only: bool) {
    if !read_only {
        tidy_unsaved(&folders.root, db);
    }
    ui.offers = offered_unsaved(&folders.root, db);
    ui.unreadable = unreadable_unsaved(&folders.root);
    ui.offers_stale = false;
}

// ---------------------------------------------------------------------------------------------
// Commands.

fn counts_of(list: &DeckList, db: &CardDb) -> HashMap<CardIdx, u8> {
    list.cards.iter().filter_map(|(id, n)| db.idx(id).map(|i| (i, *n))).collect()
}

fn leader_idx(list: &DeckList, db: &CardDb) -> Option<CardIdx> {
    list.leader.as_deref().and_then(|id| db.idx(id))
}

fn is_empty(list: &DeckList) -> bool {
    list.leader.is_none() && list.cards.iter().all(|(_, n)| *n == 0)
}

/// Changes the deck's list, as a step Undo can take back. Whether it changed.
fn edit(draft: &mut DeckDraft, ui: &mut DeckUi, change: impl FnOnce(&mut DeckList) -> bool) -> bool {
    let changed = ui.history.edit(&mut draft.list, change);
    if changed {
        draft.saved = false;
        ui.notice = None;
    }
    changed
}

/// The filters a deck's list starts with: its Leader's colors and the kinds a deck holds.
fn base_of(list: &DeckList, db: &CardDb) -> Filters {
    Filters::base(leader_idx(list, db).map(|l| db.def(l)))
}

/// `name copy`, or `name copy 2` and on, the first that no deck of mine or training deck has, and
/// that is a name a deck can have (40 characters).
fn free_copy_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let base: String = name.chars().take(30).collect();
    let mut n = 1;
    loop {
        let candidate = if n == 1 { format!("{base} copy") } else { format!("{base} copy {n}") };
        if !taken(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[allow(clippy::too_many_arguments)]
fn apply(
    mut incoming: MessageReader<DeckCommand>,
    mut draft: ResMut<DeckDraft>,
    mut ui: ResMut<DeckUi>,
    mut marked: ResMut<Marked>,
    mut steppers: ResMut<SteppersOn>,
    library: Res<Library>,
    folders: Res<DeckFolders>,
    mut pad: Pad,
    writes: Option<Res<NoWrites>>,
    mut screen: ResMut<NextState<Screen>>,
    name_box: Query<&EditableText, With<NameBox>>,
) {
    let read_only = writes.is_some();
    for command in incoming.read().cloned().collect::<Vec<_>>() {
        let db = library.db.clone();
        match command.clone() {
            DeckCommand::Open(None) => {
                *draft = DeckDraft { name: "New deck".to_owned(), list: DeckList::default(), notes: Vec::new(), saved: true };
                begin(&mut ui, &draft);
            }
            DeckCommand::Open(Some(name)) => {
                let found = ui
                    .entries
                    .iter()
                    .find(|e| e.name == name && e.source == Source::Mine)
                    .or_else(|| ui.entries.iter().find(|e| e.name == name && e.source == Source::Training))
                    .cloned();
                let Some(entry) = found else { continue };
                open_entry(&mut draft, &mut ui, entry, &db);
            }
            DeckCommand::OpenSim(name) => {
                let found = ui.entries.iter().find(|e| e.name == name && e.source == Source::Sim).cloned();
                let Some(entry) = found else { continue };
                open_entry(&mut draft, &mut ui, entry, &db);
            }
            DeckCommand::OpenTraining(name) => {
                let found = ui.entries.iter().find(|e| e.name == name && e.source == Source::Training).cloned();
                let Some(entry) = found else { continue };
                open_entry(&mut draft, &mut ui, entry, &db);
            }
            DeckCommand::OpenUnsaved(id) => {
                let Some(found) = ui.offers.iter().find(|u| u.id == id).cloned() else { continue };
                if read_only {
                    continue;
                }
                match adopt(&mut ui, &folders, &found.id) {
                    Ok(slot) => {
                        *draft = DeckDraft { name: found.name.clone(), list: found.list.clone(), notes: found.notes.clone(), saved: false };
                        begin(&mut ui, &draft);
                        ui.disk = match &found.from {
                            Some(from) => (from.name.clone(), read_bytes(&from.bytes, &db).0),
                            None => (String::new(), DeckList::default()),
                        };
                        ui.unread = found.from.iter().flat_map(|from| read_bytes(&from.bytes, &db).1).map(|(_, line)| line).collect();
                        ui.held = found.from.clone();
                        ui.slot = Some(slot);
                        ui.unsaved_last = Some(found.bytes.clone());
                    }
                    Err(e) => {
                        ui.dialog = Some(Dialog::Say(format!("Those unsaved changes can't be opened: {e}")));
                        refresh(&mut ui, &folders, &db, false);
                    }
                }
            }
            DeckCommand::ThrowAwayUnsaved(id) => {
                if read_only {
                    continue;
                }
                if let Err(e) = discard_unsaved(&folders.root, &id) {
                    ui.dialog = Some(Dialog::Say(format!("The unsaved changes weren't thrown away: {e}")));
                }
                refresh(&mut ui, &folders, &db, false);
            }
            DeckCommand::ShowUnread => {
                if !ui.unread.is_empty() {
                    ui.dialog = Some(Dialog::Unread(ui.unread.clone()));
                }
            }
            DeckCommand::ClearFind => {
                ui.find.clear();
                ui.push_find = true;
            }
            DeckCommand::SetLeader(card) => {
                if db.def(card).kind == CardKind::Leader {
                    let id = db.def(card).id.clone();
                    edit(&mut draft, &mut ui, |l| deck_edit::set_leader(l, &id));
                }
            }
            DeckCommand::ClearLeader => {
                edit(&mut draft, &mut ui, deck_edit::clear_leader);
            }
            DeckCommand::Add(card) => {
                edit(&mut draft, &mut ui, |l| deck_edit::add(l, db.def(card), &db));
            }
            DeckCommand::AddMany(card) => {
                edit(&mut draft, &mut ui, |l| deck_edit::add_many(l, db.def(card), &db));
            }
            DeckCommand::Remove(card) => {
                let id = db.def(card).id.clone();
                edit(&mut draft, &mut ui, |l| deck_edit::take_one(l, &id));
            }
            DeckCommand::RemoveAll(card) => {
                let id = db.def(card).id.clone();
                edit(&mut draft, &mut ui, |l| deck_edit::take_all(l, &id));
            }
            DeckCommand::Clear => {
                edit(&mut draft, &mut ui, deck_edit::clear);
            }
            DeckCommand::TakeOut => {
                edit(&mut draft, &mut ui, |l| deck_edit::take_out_misfits(l, &db));
            }
            DeckCommand::Undo => {
                if ui.history.undo(&mut draft.list) {
                    draft.saved = draft.list == ui.disk.1 && draft.name == ui.disk.0;
                    ui.notice = None;
                }
            }
            DeckCommand::SetFormat(format) => {
                edit(&mut draft, &mut ui, |l| deck_edit::set_format(l, format));
                ui.menu = None;
            }
            DeckCommand::Save | DeckCommand::SaveAsCopy => {
                if matches!(ui.dialog, Some(Dialog::Changed { .. })) {
                    ui.dialog = None;
                }
                let name = name_box.iter().next().map_or_else(|| draft.name.clone(), |n| n.value().to_string());
                if name != draft.name {
                    draft.name = name;
                }
                let kind = if command == DeckCommand::Save { SaveKind::Save } else { SaveKind::Copy };
                let name = draft.name.clone();
                save(&mut draft, &mut ui, &folders, &db, kind, name, false, read_only);
            }
            DeckCommand::Copy => {
                let text = list_text(&draft.list);
                let lines = text.lines().count();
                match pad.put(text) {
                    Ok(()) => ui.notice = Some(format!("Copied {lines} lines")),
                    Err(e) => ui.dialog = Some(Dialog::Say(format!("The list couldn't be copied: {e}"))),
                }
            }
            DeckCommand::Paste => match pad.take() {
                Ok(text) => paste(&mut draft, &mut ui, &text, &db),
                Err(e) => ui.dialog = Some(Dialog::Say(format!("Nothing was pasted: {e}"))),
            },
            DeckCommand::PasteText(text) => paste(&mut draft, &mut ui, &text, &db),
            DeckCommand::PasteLines => {
                if let Some(text) = pad.take().ok().filter(|t| t.trim().contains('\n')) {
                    paste(&mut draft, &mut ui, &text, &db);
                }
            }
            DeckCommand::Delete => {
                if let Some(name) = ui.opened_as().map(str::to_owned) {
                    let (file_as, unsaved_as) = deleted_names(&folders.root, &name);
                    ui.dialog = Some(Dialog::Delete { name, file_as, unsaved_as: (!draft.saved).then_some(unsaved_as) });
                }
            }
            DeckCommand::Read(card) => ui.reader = Some(card),
            DeckCommand::Close => close(&mut ui, &draft, &mut screen),
            DeckCommand::No => {
                if ui.dialog.take().is_none() {
                    ui.menu = None;
                    ui.panel = None;
                }
            }
            DeckCommand::Yes => answer(&mut draft, &mut ui, &folders, &db, read_only),
            DeckCommand::Search(text) => ui.push_search = Some(text),
            DeckCommand::ClearFilters => {
                let base = base_of(&draft.list, &db);
                ui.filters = ui.filters.cleared(&base);
                ui.push_search = Some(String::new());
                ui.find.clear();
                ui.push_find = true;
            }
            DeckCommand::ShowSteppers => steppers.0 = true,
            DeckCommand::OpenPanel(group) => ui.panel = Some(group),
            DeckCommand::ShowBanned => ui.filters.show_banned = true,
        }
        if matches!(
            command,
            DeckCommand::Add(_)
                | DeckCommand::AddMany(_)
                | DeckCommand::Remove(_)
                | DeckCommand::RemoveAll(_)
                | DeckCommand::Clear
                | DeckCommand::Undo
                | DeckCommand::TakeOut
                | DeckCommand::SetLeader(_)
                | DeckCommand::ClearLeader
        ) && !marked.pinned.is_empty()
        {
            marked.pinned.clear();
        }
    }
}

/// A deck is open: the builder shows, its boxes take the deck's name and a clean search, and
/// there is nothing to take back yet.
fn begin(ui: &mut DeckUi, draft: &DeckDraft) {
    ui.view = View::Builder;
    ui.filters = Filters::default();
    ui.filtered_for = None;
    ui.dialog = None;
    ui.reader = None;
    ui.menu = None;
    ui.panel = None;
    ui.find.clear();
    ui.notice = None;
    ui.held = None;
    ui.unread.clear();
    ui.offers.clear();
    ui.offers_stale = true;
    ui.history.clear();
    ui.disk = (draft.name.clone(), draft.list.clone());
    ui.push_fields = true;
    ui.push_find = true;
    ui.focus_search = true;
}

fn open_entry(draft: &mut DeckDraft, ui: &mut DeckUi, entry: Entry, db: &CardDb) {
    let mut list = entry.list.clone();
    let name = match entry.source {
        Source::Mine | Source::Sim => entry.name.clone(),
        Source::Training => {
            list.format = DeckFormat::Standard;
            if !problems(&list, db).is_empty() {
                list.format = DeckFormat::Unlimited;
            }
            format!("{} copy", entry.name)
        }
    };
    *draft = DeckDraft { name, list, notes: entry.notes.clone(), saved: true };
    begin(ui, draft);
    if entry.source == Source::Mine {
        ui.held = Some(Held { name: entry.name.clone(), bytes: entry.bytes.clone(), complete: entry.unread.is_empty() });
    }
    ui.unread = entry.unread;
}

/// Saves the deck under `name`. A `Save` of a deck of mine under a new name renames it: the old file
/// goes where deleted decks go. A `Copy` keeps the deck it was opened as, and under an unchanged
/// name takes a free one. A name that another deck of mine has asks first, and so does a file that
/// was changed outside the app. What a save replaces is kept in `decks/mine/deleted/` first. A name
/// the app doesn't allow is replaced in the box by the nearest one that it does.
#[allow(clippy::too_many_arguments)]
fn save(
    draft: &mut DeckDraft,
    ui: &mut DeckUi,
    folders: &DeckFolders,
    db: &CardDb,
    kind: SaveKind,
    name: String,
    replace: bool,
    read_only: bool,
) {
    if read_only {
        ui.dialog = Some(Dialog::Say("A screenshot saves no deck.".to_owned()));
        return;
    }
    if let Some((nearest, line)) = nearest_name(&name) {
        draft.name = nearest;
        ui.push_name = true;
        ui.notice = Some(line);
        return;
    }
    let mut name = name;
    let held_name = ui.opened_as().map(str::to_owned);
    if kind == SaveKind::Copy && held_name.as_deref().is_some_and(|o| o.to_lowercase() == name.to_lowercase()) {
        let taken = |n: &str| ui.entries.iter().any(|e| e.source != Source::Sim && e.name.to_lowercase() == n.to_lowercase());
        name = free_copy_name(&name, taken);
    }
    if draft.name != name {
        draft.name = name.clone();
        ui.push_name = true;
    }
    let was_complete = ui.held.as_ref().is_none_or(|h| h.complete);
    let how = How { replace, copy: kind == SaveKind::Copy };
    match save_deck_from(&folders.root, &name, &draft.list, &draft.notes, ui.held.as_ref(), how) {
        Ok(saved) => {
            let new = saved.name.clone();
            draft.saved = true;
            ui.disk = (draft.name.clone(), draft.list.clone());
            ui.held = Some(Held { name: new.clone(), bytes: saved.bytes.clone(), complete: true });
            ui.unread.clear();
            let in_deleted = |path: &Path| format!("decks/mine/deleted/{}", path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned()));
            if let (SaveKind::Save, Some(old)) = (kind, &held_name)
                && *old != new
            {
                ui.renames.push((old.clone(), new.clone()));
            }
            let mut notice = match (&saved.moved_aside, &saved.aside_to, &saved.aside_error) {
                (Some(old), to, _) => {
                    let to = to.as_deref().map_or_else(|| format!("decks/mine/deleted/{old}.txt"), in_deleted);
                    format!("Renamed {old} to {new}. The original is in {to}")
                }
                (None, _, Some(e)) => format!(
                    "Saved as {new}. The deck {} is still in decks/mine: {e}",
                    held_name.as_deref().unwrap_or("it was opened as")
                ),
                (None, _, None) if kind == SaveKind::Copy => format!("Saved a copy as decks/mine/{new}.txt"),
                (None, _, None) => format!("Saved as decks/mine/{new}.txt"),
            };
            if let Some(kept) = saved.kept.first() {
                let what = if was_complete { "What it replaced is kept" } else { "The original is kept" };
                notice += &format!(". {what} in {}", in_deleted(kept));
            }
            ui.notice = Some(notice);
            refresh(ui, folders, db, false);
        }
        Err(SaveDeckError::Exists) => ui.dialog = Some(Dialog::Overwrite(name, kind)),
        Err(SaveDeckError::ChangedOutside(file)) => ui.dialog = Some(Dialog::Changed { file, name, kind, taken: false }),
        Err(SaveDeckError::ChangedOutsideAndTaken { file, .. }) => ui.dialog = Some(Dialog::Changed { file, name, kind, taken: true }),
        Err(e) => ui.dialog = Some(Dialog::Say(e.to_string())),
    }
}

/// Reads the pasted text. With nothing in the deck its cards go in at once. Otherwise they wait for
/// a yes, because they would replace the deck. Lines that weren't cards are listed either way.
fn paste(draft: &mut DeckDraft, ui: &mut DeckUi, text: &str, db: &CardDb) {
    let (mut list, unread) = read_list(text, db);
    let unread: Vec<String> = unread.into_iter().map(|(_, line)| line).collect();
    if list.format != DeckFormat::Unlimited {
        list.format = draft.list.format;
    }
    let cards = list.leader.is_some() || list.cards.iter().any(|(_, n)| *n > 0);
    if !cards && unread.is_empty() {
        ui.dialog = Some(Dialog::Say("Nothing was pasted: the clipboard has no deck lines.".to_owned()));
    } else if !cards {
        ui.dialog = Some(Dialog::Pasted { list, unread, replaces: false });
    } else if is_empty(&draft.list) {
        edit(draft, ui, |l| deck_edit::replace(l, list));
        if !unread.is_empty() {
            ui.dialog = Some(Dialog::Unread(unread));
        }
    } else {
        ui.dialog = Some(Dialog::Pasted { list, unread, replaces: true });
    }
}

fn answer(draft: &mut DeckDraft, ui: &mut DeckUi, folders: &DeckFolders, db: &CardDb, read_only: bool) {
    match ui.dialog.take() {
        Some(Dialog::Pasted { list, replaces: true, .. }) => {
            edit(draft, ui, |l| deck_edit::replace(l, list));
        }
        Some(Dialog::Overwrite(name, kind) | Dialog::Changed { name, kind, .. }) => {
            save(draft, ui, folders, db, kind, name, true, read_only);
        }
        Some(Dialog::Delete { .. }) if read_only => ui.dialog = Some(Dialog::Say("A screenshot deletes no deck.".to_owned())),
        Some(Dialog::Delete { name, unsaved_as, .. }) => {
            let unsaved = unsaved_as.is_some().then(|| deck_text(&draft.list, &draft.notes).into_bytes());
            match delete_deck_keeping(&folders.root, &name, unsaved.as_deref()) {
                Ok(done) => {
                    refresh(ui, folders, db, false);
                    ui.view = View::List;
                    ui.held = None;
                    ui.unread.clear();
                    let shown = |p: &Path| format!("decks/mine/deleted/{}", p.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned()));
                    ui.notice = Some(match done.unsaved {
                        Some(unsaved) => format!(
                            "{name} moved to {}, and your unsaved changes to {}. The list doesn't show the deck any more. Move the files back to bring it back.",
                            shown(&done.file),
                            shown(&unsaved)
                        ),
                        None => format!(
                            "{name} moved to {}. The list doesn't show it any more. Move the file back to bring it back.",
                            shown(&done.file)
                        ),
                    });
                }
                Err(e) => ui.dialog = Some(Dialog::Say(format!("{name} wasn't deleted: {e}. Nothing was changed."))),
            }
        }
        Some(Dialog::Leave) => {
            ui.view = View::List;
            ui.notice = None;
        }
        Some(Dialog::Pasted { .. } | Dialog::Unread(_) | Dialog::Say(_)) | None => {}
    }
}

/// Back one step. The large view, a menu, a panel or a question first, then the deck: with changes
/// not saved it asks, once, before leaving it. From the list it leaves the screen.
fn close(ui: &mut DeckUi, draft: &DeckDraft, screen: &mut NextState<Screen>) {
    if ui.reader.take().is_some() {
        return;
    }
    if ui.menu.take().is_some() {
        return;
    }
    if ui.panel.take().is_some() {
        return;
    }
    if ui.dialog.take().is_some() {
        return;
    }
    match ui.view {
        View::Builder if !draft.saved => ui.dialog = Some(Dialog::Leave),
        View::Builder => {
            ui.view = View::List;
            ui.notice = None;
        }
        View::List => screen.set(Screen::Start),
    }
}

// ---------------------------------------------------------------------------------------------
// Keys, text boxes, the card list.

/// The keys of the screen. The text boxes take what is typed, except while a question is up. Esc goes
/// one step back at a time: it empties the search box, then leaves the box, then closes a panel or
/// menu, and only then asks to leave the screen. The box widget takes the keys out of a box itself
/// on Esc, so `was_in` remembers which box had them at the end of the last frame.
#[allow(clippy::too_many_arguments)]
fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut typed: MessageReader<KeyboardInput>,
    focus: Option<ResMut<InputFocus>>,
    ui: Res<DeckUi>,
    mut fields: Query<&mut EditableText, TextBoxes>,
    search_box: Query<Entity, With<SearchBox>>,
    find_box: Query<Entity, With<FindBox>>,
    mut out: MessageWriter<DeckCommand>,
    mut was_in: Local<Option<Entity>>,
) {
    let Some(mut focus) = focus else { return };
    let before = was_in.take();
    let mut now = focus.get().filter(|f| fields.contains(*f));
    if ui.dialog.is_some() && now.is_some() {
        focus.clear();
        now = None;
    }
    let mut kept_box = None;
    if keys.just_pressed(KeyCode::Escape) {
        let was = before.or(now);
        let search = search_box.single().ok();
        let find = find_box.single().ok();
        if ui.reader.is_some() || ui.dialog.is_some() {
            out.write(DeckCommand::Close);
            if let (Some(b), None) = (was, &ui.dialog) {
                focus.set(b, FocusCause::Navigated);
                kept_box = Some(b);
            }
        } else if let (true, Some(b)) = (ui.view == View::Builder, was) {
            let words = fields.get(b).map_or(0, |f| f.value().to_string().chars().count());
            if words > 0 && Some(b) == search {
                out.write(DeckCommand::Search(String::new()));
                focus.set(b, FocusCause::Navigated);
                kept_box = Some(b);
            } else if words > 0 && Some(b) == find {
                out.write(DeckCommand::ClearFind);
                focus.set(b, FocusCause::Navigated);
                kept_box = Some(b);
            }
        } else if ui.view == View::Builder && ui.menu.is_none() && ui.panel.is_none() && !ui.filters.text.is_empty() {
            out.write(DeckCommand::Search(String::new()));
        } else {
            out.write(DeckCommand::Close);
        }
        *was_in = kept_box;
        return;
    }
    *was_in = now;
    let command = keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight, KeyCode::ControlLeft, KeyCode::ControlRight]);
    let free = ui.view == View::Builder && ui.dialog.is_none() && ui.reader.is_none();
    if free && command {
        // A text box keeps copy and paste of its own words, and has no undo of its own: the deck's
        // undo and save are for every key. A paste of several lines can't be a box's: the boxes
        // refuse it, and it is the deck's. So is a copy, unless words are marked in the box.
        if keys.just_pressed(KeyCode::KeyZ) {
            out.write(DeckCommand::Undo);
        }
        if keys.just_pressed(KeyCode::KeyS) {
            out.write(DeckCommand::Save);
        }
        if keys.just_pressed(KeyCode::KeyC) {
            let marked = now.and_then(|b| fields.get(b).ok()).is_some_and(|f| !f.editor().raw_selection().is_collapsed());
            if !marked {
                out.write(DeckCommand::Copy);
            }
        }
        if keys.just_pressed(KeyCode::KeyV) {
            out.write(if now.is_none() { DeckCommand::Paste } else { DeckCommand::PasteLines });
        }
    }
    if ui.view != View::Builder || ui.dialog.is_some() || ui.reader.is_some() || focus.get().is_some() {
        return;
    }
    for event in typed.read() {
        if event.state != ButtonState::Pressed || command {
            continue;
        }
        if let (Key::Character(text), Ok(entity)) = (&event.logical_key, search_box.single())
            && let Ok(mut field) = fields.get_mut(entity)
        {
            focus.set(entity, FocusCause::Navigated);
            field.queue_edit(TextEdit::Insert(text.clone()));
            return;
        }
    }
}

/// A click anywhere but in a text box takes the keys out of the box, so the deck's own keys (copy,
/// paste) work, and typing goes back to the search box by itself.
fn blur_on_click(
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    focus: Option<ResMut<InputFocus>>,
    boxes: Query<(Entity, &Hovered), TextBoxes>,
    ui: Res<DeckUi>,
) {
    let (Some(mouse), Some(mut focus)) = (mouse, focus) else { return };
    if ui.view != View::Builder || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if focus.get().is_some_and(|f| boxes.get(f).is_ok_and(|(_, h)| !h.get())) {
        focus.clear();
    }
}

/// The name box, the search box and the small search box follow the deck and the filters: a deck
/// that was just opened puts its name in the box and empties the search, and what is typed changes
/// them.
#[allow(clippy::too_many_arguments)]
fn sync_fields(
    mut ui: ResMut<DeckUi>,
    mut draft: ResMut<DeckDraft>,
    mut names: Query<&mut EditableText, OnlyName>,
    mut searches: Query<(Entity, &mut EditableText), OnlySearch>,
    mut finds: Query<&mut EditableText, OnlyFind>,
    mut hints: Query<&mut Visibility, With<SearchHint>>,
    focus: Option<ResMut<InputFocus>>,
) {
    let (Ok(mut name), Ok((search_box, mut search)), Ok(mut find)) =
        (names.single_mut(), searches.single_mut(), finds.single_mut())
    else {
        return;
    };
    if ui.push_name {
        ui.push_name = false;
        name.editor_mut().set_text(&draft.name);
        name.queue_edit(TextEdit::TextEnd(false));
    }
    if ui.push_find {
        ui.push_find = false;
        find.editor_mut().set_text("");
    } else {
        let finding = find.value().to_string();
        if finding != ui.find {
            ui.find = finding;
        }
    }
    if ui.push_fields {
        ui.push_fields = false;
        name.editor_mut().set_text(&draft.name);
        search.editor_mut().set_text("");
        name.queue_edit(TextEdit::TextEnd(false));
    } else if ui.push_search.is_some() {
        let text = ui.push_search.take().unwrap_or_default();
        search.editor_mut().set_text(&text);
        ui.filters.text = text;
    } else {
        let typed = name.value().to_string();
        if typed != draft.name && ui.view == View::Builder {
            draft.name = typed;
            draft.saved = false;
            ui.notice = None;
        }
        let looking = search.value().to_string();
        if looking != ui.filters.text {
            ui.filters.text = looking;
        }
    }
    if ui.focus_search && ui.view == View::Builder {
        ui.focus_search = false;
        if let Some(mut focus) = focus {
            focus.set(search_box, FocusCause::Navigated);
        }
    }
    let empty = search.value().to_string().is_empty();
    for mut hint in &mut hints {
        hint.set_if_neq(if empty { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Works out the card list again when the Leader, the format or a filter changed, and goes to its
/// top. A card added or taken away changes the counts the list shows, not the place. A new Leader
/// sets the filters again: its colors, and the kinds a deck holds.
fn sync_catalog(
    mut ui: ResMut<DeckUi>,
    draft: Res<DeckDraft>,
    library: Res<Library>,
    mut view: ResMut<GridView>,
    mut grids: Query<&mut ScrollPosition, With<card_grid::CardGrid>>,
) {
    let db = &library.db;
    let leader = leader_idx(&draft.list, db);
    if ui.filtered_for != Some(leader) {
        let sort = ui.filters.sort;
        ui.filters = Filters { sort, ..base_of(&draft.list, db) };
        ui.filtered_for = Some(leader);
        ui.panel = None;
        ui.push_search = Some(String::new());
    }
    let key = (leader, draft.list.format, ui.filters.clone());
    if ui.key.as_ref() != Some(&key) {
        let ctx = Ctx::new(db, &ui.printed);
        let found = deck_find::catalog(&ctx, leader, draft.list.format, &ui.filters);
        view.shown = found.shown.clone();
        view.format = draft.list.format;
        view.empty = if found.shown.is_empty() {
            deck_find::empty_note(&ui.filters, &base_of(&draft.list, db))
        } else {
            String::new()
        };
        view.rev += 1;
        for mut at in &mut grids {
            at.y = 0.0;
        }
        ui.catalog = found;
        ui.key = Some(key);
    }
    let counts = counts_of(&draft.list, db);
    if counts != ui.counts || view.leader != leader {
        view.counts.clone_from(&counts);
        view.leader = leader;
        view.rev += 1;
        ui.counts = counts;
    }
}

fn track_hover(chips: Query<(&ProblemChip, &Hovered)>, mut marked: ResMut<Marked>) {
    let now: Vec<String> = chips.iter().filter(|(_, h)| h.get()).flat_map(|(c, _)| c.cards.clone()).collect();
    if marked.hover != now {
        marked.hover = now;
    }
}

/// This run's claim on `decks/mine/.unsaved/`, made when it is first needed.
fn run_of<'a>(run: &'a mut Option<(PathBuf, Run)>, slot: &mut Option<u64>, folders: &DeckFolders) -> Result<&'a mut Run, String> {
    if run.as_ref().is_none_or(|(root, _)| *root != folders.root) {
        *run = Some((folders.root.clone(), Run::start(&folders.root)?));
        *slot = None;
    }
    Ok(&mut run.as_mut().expect("the run was just made").1)
}

/// Takes over the unsaved changes in the offered file `id` as this run's own.
fn adopt(ui: &mut DeckUi, folders: &DeckFolders, id: &str) -> Result<u64, String> {
    run_of(&mut ui.run, &mut ui.slot, folders)?.adopt(id).map_err(|e| e.to_string())
}

/// Writes `bytes` as the unsaved file of the open deck. A run whose folder or lock file has gone
/// is started again, and its old file is taken away once the new one is written.
fn keep(ui: &mut DeckUi, folders: &DeckFolders, bytes: &[u8]) -> Result<(), String> {
    let gone = ui.run.as_ref().is_some_and(|(_, run)| run.check(None, &[]) == Check::Rebuild);
    let (old_run, old_slot) = if gone { (ui.run.take(), ui.slot.take()) } else { (None, None) };
    let written = run_of(&mut ui.run, &mut ui.slot, folders).and_then(|run| {
        let slot = *ui.slot.get_or_insert_with(|| run.new_slot());
        if run.check(Some(slot), bytes) == Check::Fine { Ok(()) } else { run.write(slot, bytes) }
    });
    match (&written, old_run) {
        (Ok(()), Some((_, run))) => {
            if let Some(slot) = old_slot {
                run.clear(slot);
            }
        }
        (Err(_), Some(old)) => (ui.run, ui.slot) = (Some(old), old_slot),
        _ => {}
    }
    written
}

/// Keeps the open deck's unsaved changes in a file of this run's own in `decks/mine/.unsaved/` while
/// the deck has any, so no end of the app (a closed window, Cmd+Q, a crash) loses them, and takes
/// the file away when the deck is saved, left, or back to the saved state. Twice a second it looks
/// that the folder, the lock and the file are still there and writes them again when they aren't;
/// while that fails a line says so. A screenshot writes nothing.
fn keep_unsaved(
    mut ui: ResMut<DeckUi>,
    draft: Res<DeckDraft>,
    folders: Res<DeckFolders>,
    library: Res<Library>,
    writes: Option<Res<NoWrites>>,
    time: Res<Time<Real>>,
    mut looked: Local<f32>,
) {
    let now = time.elapsed_secs();
    let due = now - *looked >= 0.5;
    if due {
        *looked = now;
    }
    let want = (ui.view == View::Builder && !draft.saved).then(|| unsaved_bytes(&draft.name, ui.held.as_ref(), &draft.list, &draft.notes));
    match want {
        Some(_) if writes.is_some() => {}
        Some(bytes) => {
            let unchanged = ui.unsaved_last.as_deref() == Some(bytes.as_slice());
            if !due && (unchanged || ui.unsaved_failed.as_deref() == Some(bytes.as_slice())) {
                return;
            }
            let written = keep(ui.bypass_change_detection(), &folders, &bytes);
            let (failed, error) = (ui.unsaved_failed.is_some(), ui.unsaved_error.clone());
            match written {
                Ok(()) => {
                    let inner = ui.bypass_change_detection();
                    inner.unsaved_last = Some(bytes);
                    inner.unsaved_failed = None;
                    inner.unsaved_error = None;
                    if failed || error.is_some() {
                        ui.set_changed();
                    }
                }
                Err(e) => {
                    let inner = ui.bypass_change_detection();
                    inner.unsaved_failed = Some(bytes);
                    inner.unsaved_error = Some(e.clone());
                    if error.as_deref() != Some(e.as_str()) {
                        ui.set_changed();
                    }
                }
            }
        }
        None => {
            if ui.slot.is_some()
                && let (Some(slot), Some((_, run))) = (ui.slot.take(), &ui.run)
            {
                run.clear(slot);
            }
            if ui.unsaved_last.is_some() {
                ui.unsaved_last = None;
            }
            if ui.unsaved_failed.is_some() {
                ui.unsaved_failed = None;
            }
            if ui.unsaved_error.is_some() {
                ui.unsaved_error = None;
            }
            if ui.view == View::List && ui.offers_stale {
                read_offers(&mut ui, &folders, &library.db, writes.is_some());
            }
        }
    }
}

/// Remembers how far the open panel is scrolled.
fn remember_panel_scroll(panels: Query<&ScrollPosition, With<FilterPanel>>, mut ui: ResMut<DeckUi>) {
    if let Ok(at) = panels.single()
        && (at.y - ui.panel_scroll).abs() > 0.5
    {
        ui.panel_scroll = at.y;
    }
}

/// A panel drawn again opens where it was scrolled to.
fn restore_panel_scroll(mut panels: Query<&mut ScrollPosition, Added<FilterPanel>>, ui: Res<DeckUi>) {
    for mut at in &mut panels {
        at.y = ui.panel_scroll;
    }
}

/// After layout: the chips of the band that begin below its two lines are counted in the words at
/// its end.
fn count_hidden_problems(
    band: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform), With<ProblemBand>>,
    chips: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform), With<ProblemChip>>,
    mut more: Query<&mut Text, With<MoreProblems>>,
) {
    let Ok(mut text) = more.single_mut() else { return };
    let words = match band.single() {
        Ok((band, at)) => {
            let bottom = at.translation.y + band.size().y / 2.0;
            let below = chips.iter().filter(|(chip, at)| at.translation.y - chip.size().y / 2.0 >= bottom - 0.5).count();
            if below == 0 { String::new() } else { format!("and {below} more") }
        }
        Err(_) => String::new(),
    };
    if text.0 != words {
        text.0 = words;
    }
}

/// After layout: a panel or menu is no taller than what is left of the window under its button,
/// and scrolls inside.
fn limit_boxes(
    root: Query<&ComputedNode, With<DeckRoot>>,
    mut boxes: Query<(&FitBox, &mut Node, &ChildOf)>,
    parents: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform)>,
) {
    let Ok(root) = root.single() else { return };
    let window = root.size().y * root.inverse_scale_factor;
    for (fit, mut node, parent) in &mut boxes {
        let Ok((under, at)) = parents.get(parent.parent()) else { continue };
        let bottom = (at.translation.y + under.size().y / 2.0) * under.inverse_scale_factor;
        let want = (window - bottom - 8.0).clamp(80.0, fit.0);
        if node.max_height != px(want) {
            node.max_height = px(want);
        }
    }
}

fn sync_view(
    ui: Res<DeckUi>,
    mut panes: Query<(&Pane, &mut Node), Without<FindWrap>>,
    mut finds: Query<&mut Node, With<FindWrap>>,
) {
    for (pane, mut node) in &mut panes {
        let shown = (*pane == Pane::List) == (ui.view == View::List);
        let want = if shown { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    let finding = matches!(ui.panel, Some(Group::Archetype | Group::Set));
    for mut node in &mut finds {
        let want = if finding { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Drawing.

fn enter(
    mut commands: Commands,
    mut ui: ResMut<DeckUi>,
    mut marked: ResMut<Marked>,
    mut steppers: ResMut<SteppersOn>,
    library: Res<Library>,
    folders: Res<DeckFolders>,
    writes: Option<Res<NoWrites>>,
) {
    ui.view = View::List;
    refresh(&mut ui, &folders, &library.db, writes.is_some());
    if ui.printed.is_empty() {
        ui.printed = Printed::load(&folders.root);
    }
    ui.dialog = None;
    ui.reader = None;
    ui.menu = None;
    ui.panel = None;
    ui.notice = None;
    ui.key = None;
    *marked = Marked::default();
    steppers.0 = false;
    spawn_skeleton(&mut commands);
}

/// Takes the screen away, and offers the decks as they are now on Play vs AI.
fn exit(
    mut commands: Commands,
    roots: Query<Entity, ScreenParts>,
    mut library: ResMut<Library>,
    mut ui: ResMut<DeckUi>,
    folders: Res<DeckFolders>,
    form: Option<ResMut<StartForm>>,
) {
    for root in &roots {
        commands.entity(root).despawn();
    }
    let old = std::mem::take(&mut library.decks);
    library.decks = deck_choices(&folders.root.join("decks"), &library.db);
    let renames = std::mem::take(&mut ui.renames);
    if let Some(mut form) = form {
        form.rebind(&old, &library.decks, &renames);
    }
}

fn region(kind: Region, node: Node) -> impl Bundle {
    (kind, node)
}

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

fn text_box(editable: EditableText, font: f32, border: Color) -> impl Bundle {
    (
        TextInput,
        editable,
        EditableTextFilter::new(|c| c != '\n' && c != '\r'),
        TextLayout::no_wrap(),
        style::font(font),
        TextColor(style::TEXT),
        TextCursorStyle::default(),
        Hovered::default(),
        BorderColor::all(border),
        BackgroundColor(style::BACKGROUND),
    )
}

fn spawn_skeleton(commands: &mut Commands) {
    let mut root = commands.spawn((
        DeckRoot,
        Node {
            width: percent(100),
            height: percent(100),
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(style::BACKGROUND),
    ));
    root.with_children(|root| {
        root.spawn((
            Pane::List,
            region(
                Region::List,
                Node {
                    flex_grow: 1.0,
                    min_height: px(0),
                    padding: UiRect::all(px(32)),
                    overflow: Overflow::scroll_y(),
                    ..column(14.0)
                },
            ),
            ScrollArea,
        ));
        root.spawn((Pane::Builder, Node { flex_grow: 1.0, min_height: px(0), ..column(0.0) })).with_children(|b| {
            b.spawn((
                Node {
                    height: px(48),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    padding: UiRect::axes(px(16), px(0)),
                    ..default()
                },
                BackgroundColor(style::PANEL),
            ))
            .with_children(|bar| {
                bar.spawn((
                    style::small_button("Decks", Look::Plain),
                    observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                        out.write(DeckCommand::Close);
                    }),
                ));
                bar.spawn((
                    NameBox,
                    text_box(
                        EditableText { allow_newlines: false, max_characters: Some(40), ..default() },
                        style::HEADING,
                        style::BUTTON,
                    ),
                    Node {
                        width: px(220),
                        flex_shrink: 0.0,
                        padding: UiRect::axes(px(8), px(3)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                ));
                bar.spawn(region(
                    Region::Top,
                    Node { flex_grow: 1.0, align_items: AlignItems::Center, column_gap: px(10), ..default() },
                ));
            });
            b.spawn(region(Region::Band, column(0.0)));
            // The deck, across the top: the Leader, its cards by kind, and the numbers.
            b.spawn((
                Node {
                    height: px(DECK_AREA),
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(10), px(6)),
                    column_gap: px(14),
                    border: UiRect::bottom(px(1)),
                    ..default()
                },
                BorderColor::all(style::BUTTON),
            ))
            .with_children(|deck| {
                deck.spawn(region(
                    Region::Leader,
                    Node { width: px(LEADER_BLOCK), flex_shrink: 0.0, ..column(4.0) },
                ));
                deck.spawn(Node { flex_grow: 1.0, flex_basis: px(0), min_width: px(0), column_gap: px(4), ..default() })
                    .with_children(|rows| {
                        let area = rows
                            .spawn((
                                region(
                                    Region::Rows,
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: px(0),
                                        min_width: px(0),
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(16),
                                        align_items: AlignItems::FlexStart,
                                        overflow: Overflow::scroll_y(),
                                        ..default()
                                    },
                                ),
                                ScrollArea,
                            ))
                            .id();
                        rows.spawn(crate::panel::scrollbar(area));
                    });
                deck.spawn(region(
                    Region::Bars,
                    Node { width: px(BARS_BLOCK), flex_shrink: 0.0, ..column(6.0) },
                ));
            });
            // The card list, across the bottom.
            b.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                padding: UiRect::axes(px(10), px(6)),
                ..column(6.0)
            })
            .with_children(|list| {
                list.spawn(region(Region::Counts, Node { flex_shrink: 0.0, ..column(2.0) }));
                list.spawn(Node { height: px(30), flex_shrink: 0.0, column_gap: px(12), align_items: AlignItems::Center, ..default() })
                    .with_children(|row| {
                        row.spawn(Node { flex_grow: 1.0, height: percent(100), ..default() }).with_children(|s| {
                            s.spawn((
                                SearchBox,
                                text_box(EditableText { allow_newlines: false, ..default() }, style::BODY, style::MUTED),
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    padding: UiRect::axes(px(8), px(4)),
                                    border: UiRect::all(px(1)),
                                    border_radius: BorderRadius::all(px(4)),
                                    ..default()
                                },
                            ));
                            s.spawn((
                                SearchHint,
                                Node { position_type: PositionType::Absolute, left: px(9), top: px(5), ..default() },
                                Pickable::IGNORE,
                                style::text("Search name, number, type, effect", style::BODY, style::MUTED),
                            ));
                        });
                        row.spawn(region(Region::Found, Node { flex_shrink: 0.0, ..default() }));
                        row.spawn(region(Region::Sort, Node { flex_shrink: 0.0, ..default() }));
                    });
                list.spawn(Node { flex_shrink: 0.0, column_gap: px(14), align_items: AlignItems::Center, ..default() })
                    .with_children(|row| {
                        row.spawn(region(
                            Region::Chips,
                            Node { column_gap: px(6), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() },
                        ));
                        row.spawn((
                            FindWrap,
                            Node { display: Display::None, column_gap: px(6), align_items: AlignItems::Center, ..default() },
                        ))
                        .with_children(|find| {
                            find.spawn(style::text("Find in the list:", style::SMALL, style::MUTED));
                            find.spawn((
                                FindBox,
                                text_box(EditableText { allow_newlines: false, ..default() }, style::SMALL, style::MUTED),
                                Node {
                                    width: px(180),
                                    padding: UiRect::axes(px(6), px(3)),
                                    border: UiRect::all(px(1)),
                                    border_radius: BorderRadius::all(px(4)),
                                    ..default()
                                },
                            ));
                        });
                    });
                list.spawn(Node { flex_grow: 1.0, flex_basis: px(0), min_height: px(0), column_gap: px(4), ..default() })
                    .with_children(|g| {
                        let area = g.spawn(card_grid::grid_box()).id();
                        g.spawn(crate::panel::scrollbar(area));
                    });
            });
        });
    });
}

/// Everything `redraw` needs to say about the deck.
struct Facts<'a> {
    db: &'a CardDb,
    ctx: Ctx<'a>,
    draft: &'a DeckDraft,
    ui: &'a DeckUi,
    problems: Vec<String>,
    unplayable: Vec<(CardIdx, u8)>,
    misfit_copies: u32,
    head: Option<Handle<Image>>,
}

#[allow(clippy::too_many_arguments)]
fn redraw(
    mut commands: Commands,
    ui: Res<DeckUi>,
    draft: Res<DeckDraft>,
    marked: Res<Marked>,
    library: Res<Library>,
    head: Option<Res<ArrowHead>>,
    mut art: Option<ResMut<CardArt>>,
    regions: Query<(Entity, &Region)>,
    added: Query<(), Added<Region>>,
    overlays: Query<Entity, With<Overlay>>,
) {
    let all = ui.is_changed() || draft.is_changed() || !added.is_empty();
    if !(all || marked.is_changed()) {
        return;
    }
    let db: &CardDb = &library.db;
    let found = if draft.list.leader.is_some() || !is_empty(&draft.list) { problems(&draft.list, db) } else { Vec::new() };
    let facts = Facts {
        db,
        ctx: Ctx::new(db, &ui.printed),
        draft: &draft,
        ui: &ui,
        problems: found,
        unplayable: unplayable(&draft.list, db),
        misfit_copies: deck_edit::misfit_copies(&draft.list, db),
        head: head.map(|h| h.0.clone()),
    };
    for (entity, kind) in &regions {
        let deck_part = matches!(kind, Region::Leader | Region::Rows | Region::Bars);
        if !(all || deck_part) {
            continue;
        }
        commands.entity(entity).despawn_related::<Children>();
        if (*kind == Region::List) != (ui.view == View::List) {
            continue;
        }
        let mut e = commands.entity(entity);
        e.with_children(|c| match kind {
            Region::List => list_view(c, &facts, art.as_deref_mut()),
            Region::Top => top_bar(c, &facts),
            Region::Band => band(c, &facts),
            Region::Counts => counts(c, &facts),
            Region::Found => found_count(c, &facts),
            Region::Sort => sort_menu(c, &facts),
            Region::Chips => chips(c, &facts),
            Region::Leader => leader_block(c, &facts, art.as_deref_mut(), &marked),
            Region::Rows => deck_rows(c, &facts, art.as_deref_mut(), &marked),
            Region::Bars => bars(c, &facts),
        });
    }
    if all {
        for overlay in &overlays {
            commands.entity(overlay).despawn();
        }
        overlays_of(&mut commands, &facts, art.as_deref_mut());
    }
}

fn arrow(c: &mut ChildSpawnerCommands, head: Option<&Handle<Image>>, turn: f32, size: f32) {
    let Some(head) = head else { return };
    c.spawn((
        Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() },
        ImageNode { color: style::TEXT, ..ImageNode::new(head.clone()) },
        UiTransform::from_rotation(Rot2::degrees(turn)),
        Pickable::IGNORE,
    ));
}

fn chip(label: &str, on: bool) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        if on { Look::Chosen } else { Look::Plain },
        Node {
            padding: UiRect::axes(px(7), px(3)),
            border_radius: BorderRadius::all(px(4)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(if on { style::CHOSEN } else { style::BUTTON }),
        children![style::centered(label.to_owned(), style::SMALL, style::TEXT)],
    )
}

/// A chip that switches `value` on and off in one of the filters' lists.
fn chip_of<T: PartialEq + Clone + Send + Sync + 'static>(
    c: &mut ChildSpawnerCommands,
    label: &str,
    on: bool,
    value: T,
    list: fn(&mut Filters) -> &mut Vec<T>,
) {
    c.spawn((
        chip(label, on),
        observe(move |_: On<Activate>, mut ui: ResMut<DeckUi>| {
            flip(list(&mut ui.filters), value.clone());
        }),
    ));
}

/// A chip that switches one of the filters' flags.
fn chip_flag(c: &mut ChildSpawnerCommands, label: &str, on: bool, flag: fn(&mut Filters) -> &mut bool) {
    c.spawn((
        chip(label, on),
        observe(move |_: On<Activate>, mut ui: ResMut<DeckUi>| {
            let value = flag(&mut ui.filters);
            *value = !*value;
        }),
    ));
}

/// A chip the Leader's rules turn off: it shows, and does nothing.
fn chip_off(c: &mut ChildSpawnerCommands, label: &str) {
    c.spawn((
        Node {
            padding: UiRect::axes(px(7), px(3)),
            border_radius: BorderRadius::all(px(4)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(style::BACKGROUND),
        children![style::centered(label.to_owned(), style::SMALL, style::MUTED)],
    ));
}

/// A button with the drawn arrow after its label, which opens a menu or a panel under it.
fn menu_button(
    d: &mut ChildSpawnerCommands,
    f: &Facts,
    label: String,
    chosen: bool,
    marker: impl Bundle,
    on_click: impl Fn(&mut DeckUi) + Send + Sync + 'static,
) {
    d.spawn((
        Button,
        Hovered::default(),
        marker,
        if chosen { Look::Chosen } else { Look::Plain },
        Node {
            padding: UiRect::axes(px(8), px(4)),
            column_gap: px(6),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BackgroundColor(style::BUTTON),
        observe(move |_: On<Activate>, mut ui: ResMut<DeckUi>, focus: Option<ResMut<InputFocus>>| {
            if let Some(mut focus) = focus {
                focus.clear();
            }
            on_click(&mut ui);
        }),
    ))
    .with_children(|b| {
        b.spawn(style::text(label, style::SMALL, style::TEXT));
        arrow(b, f.head.as_ref(), 90.0, 9.0);
    });
}

fn menu_box(right: bool) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            top: percent(100),
            left: if right { Val::Auto } else { px(0) },
            right: if right { px(0) } else { Val::Auto },
            min_width: px(110),
            max_height: px(330),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(4)),
            row_gap: px(2),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollArea,
        FitBox(330.0),
        BorderColor::all(style::MUTED),
        BackgroundColor(style::MENU),
        GlobalZIndex(30),
    )
}

/// A button that opens a menu, and the menu under it while it is open.
fn dropdown(
    c: &mut ChildSpawnerCommands,
    f: &Facts,
    menu: Menu,
    label: String,
    chosen: bool,
    right: bool,
    items: Vec<(String, bool, DropAction)>,
) {
    c.spawn(Node { flex_shrink: 0.0, ..default() }).with_children(|d| {
        menu_button(d, f, label, chosen, (), move |ui| ui.menu = if ui.menu == Some(menu) { None } else { Some(menu) });
        if f.ui.menu == Some(menu) {
            d.spawn(menu_box(right)).with_children(|m| {
                for (text, on, action) in items {
                    m.spawn((
                        style::small_button(text, if on { Look::Chosen } else { Look::Plain }),
                        observe(move |_: On<Activate>, mut ui: ResMut<DeckUi>, mut out: MessageWriter<DeckCommand>| match &action {
                            DropAction::Format(format) => {
                                out.write(DeckCommand::SetFormat(*format));
                            }
                            DropAction::Sort(sort) => {
                                ui.filters.sort = *sort;
                                ui.menu = None;
                            }
                        }),
                    ));
                }
            });
        }
    });
}

#[derive(Clone)]
enum DropAction {
    Format(DeckFormat),
    Sort(Sort),
}

fn top_bar(c: &mut ChildSpawnerCommands, f: &Facts) {
    let format = f.draft.list.format;
    if !f.draft.saved {
        c.spawn(style::text("Not saved yet", style::SMALL, style::WARNING));
    }
    dropdown(
        c,
        f,
        Menu::Format,
        match format {
            DeckFormat::Standard => "Standard",
            DeckFormat::Unlimited => "Unlimited",
        }
        .to_owned(),
        false,
        false,
        [(DeckFormat::Standard, "Standard"), (DeckFormat::Unlimited, "Unlimited")]
            .into_iter()
            .map(|(v, t)| (t.to_owned(), v == format, DropAction::Format(v)))
            .collect(),
    );
    c.spawn(Node { flex_grow: 1.0, ..default() });
    let count = count_of(&f.draft.list);
    let (words, color) = if f.draft.list.leader.is_none() {
        (format!("{count}/{DECK_SIZE} Pick a Leader"), style::BUTTON_HOVER)
    } else if f.problems.is_empty() {
        (format!("{count}/{DECK_SIZE} Legal"), Color::srgb(0.22, 0.60, 0.32))
    } else {
        let n = f.problems.len();
        (format!("{count}/{DECK_SIZE} {n} problem{}", if n == 1 { "" } else { "s" }), Color::srgb(0.75, 0.22, 0.22))
    };
    c.spawn((
        Node { padding: UiRect::axes(px(12), px(5)), border_radius: BorderRadius::all(px(12)), ..default() },
        BackgroundColor(color),
        children![style::text(words, style::BODY, style::TEXT)],
    ));
    let action = |text: &str, look: Look, command: DeckCommand| {
        (
            style::button(text.to_owned(), look),
            observe(move |_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                out.write(command.clone());
            }),
        )
    };
    c.spawn(action("Undo", Look::Plain, DeckCommand::Undo));
    if f.draft.saved && (f.ui.held.is_some() || is_empty(&f.draft.list)) {
        c.spawn(action("Saved", Look::Plain, DeckCommand::Save));
    } else if f.draft.saved {
        c.spawn(action("Save", Look::Plain, DeckCommand::Save));
    } else {
        c.spawn(action("Save", Look::Chosen, DeckCommand::Save));
    }
    if f.ui.held.is_some() {
        c.spawn(action("Save as copy", Look::Plain, DeckCommand::SaveAsCopy));
    }
    c.spawn(action("Copy list", Look::Plain, DeckCommand::Copy));
    c.spawn(action("Paste list", Look::Plain, DeckCommand::Paste));
    if f.ui.held.is_some() {
        c.spawn(action("Delete", Look::Plain, DeckCommand::Delete));
    }
}

/// The problems of the deck, one chip for each card, and one for each that names no single card.
fn problem_groups(f: &Facts) -> Vec<(Vec<String>, String)> {
    let mut groups: Vec<(Vec<String>, String)> = Vec::new();
    for problem in &f.problems {
        let cards = problem_cards(problem, &f.draft.list);
        match groups.iter_mut().find(|(known, _)| cards.len() == 1 && *known == cards) {
            Some((_, words)) => *words = format!("{words} \u{b7} {problem}"),
            None => groups.push((cards, problem.clone())),
        }
    }
    groups
}

fn lines_of(n: usize) -> String {
    if n == 1 {
        "1 line of this deck wasn't read".to_owned()
    } else {
        format!("{n} lines of this deck weren't read")
    }
}

/// What the band under the top bar says: what just happened, lines that weren't read, the problems
/// (two lines at most, and they scroll), and cards that don't fit or don't work yet.
fn band(c: &mut ChildSpawnerCommands, f: &Facts) {
    let has_news = f.ui.notice.is_some() || !f.ui.unread.is_empty() || f.ui.unsaved_error.is_some();
    if has_news {
        c.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(16),
            row_gap: px(2),
            padding: UiRect::axes(px(16), px(3)),
            ..default()
        })
        .with_children(|line| {
            if let Some(notice) = &f.ui.notice {
                line.spawn(style::text(notice.clone(), style::SMALL, style::MUTED));
            }
            if !f.ui.unread.is_empty() {
                line.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|u| {
                    u.spawn(style::text(lines_of(f.ui.unread.len()), style::SMALL, style::WARNING));
                    u.spawn((
                        style::small_button("Show them", Look::Plain),
                        observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                            out.write(DeckCommand::ShowUnread);
                        }),
                    ));
                });
            }
            if let Some(why) = &f.ui.unsaved_error {
                line.spawn(style::text(
                    format!("Your changes can't be kept safe right now: {why}"),
                    style::SMALL,
                    style::WARNING,
                ));
            }
        });
    }
    if !f.problems.is_empty() {
        c.spawn((
            Node { padding: UiRect::axes(px(16), px(5)), column_gap: px(8), ..default() },
            BackgroundColor(Color::srgb(0.28, 0.10, 0.10)),
        ))
        .with_children(|outer| {
            let scroller = outer
                .spawn((
                    ProblemBand,
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        max_height: px(2.0 * PROBLEM_LINE + 4.0),
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::FlexStart,
                        align_items: AlignItems::Center,
                        column_gap: px(10),
                        row_gap: px(4),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollArea,
                ))
                .with_children(|band| {
                    for (cards, words) in problem_groups(f) {
                        let marks = cards.clone();
                        band.spawn((
                            Button,
                            Hovered::default(),
                            ProblemChip { cards },
                            Look::Plain,
                            Node {
                                padding: UiRect::axes(px(6), px(2)),
                                border_radius: BorderRadius::all(px(4)),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.28, 0.10, 0.10)),
                            observe(move |_: On<Activate>, mut marked: ResMut<Marked>| {
                                marked.pinned = if marked.pinned == marks { Vec::new() } else { marks.clone() };
                            }),
                            children![style::text(words, style::SMALL, style::TEXT)],
                        ));
                    }
                })
                .id();
            outer.spawn((MoreProblems, style::text("", style::SMALL, style::TEXT)));
            outer.spawn(crate::panel::scrollbar(scroller));
        });
    }
    if f.misfit_copies > 0 || !f.unplayable.is_empty() {
        c.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(8),
            row_gap: px(2),
            padding: UiRect::axes(px(16), px(2)),
            ..default()
        })
        .with_children(|row| {
            if f.misfit_copies > 0 {
                row.spawn((
                    Node { align_items: AlignItems::Center, column_gap: px(12), padding: UiRect::axes(px(8), px(3)), ..default() },
                    BackgroundColor(Color::srgb(0.30, 0.16, 0.10)),
                ))
                .with_children(|line| {
                    line.spawn(style::text(misfit_line(f.misfit_copies), style::SMALL, style::TEXT));
                    line.spawn((
                        style::small_button("Take them out", Look::Plain),
                        observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                            out.write(DeckCommand::TakeOut);
                        }),
                    ));
                });
            }
            if !f.unplayable.is_empty() {
                row.spawn((
                    Node { padding: UiRect::axes(px(8), px(3)), ..default() },
                    BackgroundColor(style::CENTER),
                    children![style::text(unplayable_line(&f.unplayable, f.db), style::SMALL, style::TEXT)],
                ));
            }
        });
    }
}

/// The group's chips, as `(label, on, enabled)` for the panel to draw, with the filters' list each
/// one flips. A group of the kind of values it holds is drawn by `panel_chips`.
fn panel_chips(p: &mut ChildSpawnerCommands, f: &Facts, group: Group) {
    let filters = &f.ui.filters;
    let label = |text: &str| {
        (style::text(text.to_owned(), style::SMALL, style::MUTED), Node { width: percent(100), ..default() })
    };
    match group {
        Group::Color => {
            let leader = leader_idx(&f.draft.list, f.db).map(|l| f.db.def(l));
            for color in COLORS {
                let word = color_word(color);
                if leader.is_none_or(|l| l.colors.contains(&color)) {
                    chip_of(p, word, filters.colors.contains(&color), color, |f| &mut f.colors);
                } else {
                    chip_off(p, word);
                }
            }
        }
        Group::Type => {
            for kind in [CardKind::Character, CardKind::Event, CardKind::Stage, CardKind::Leader] {
                chip_of(p, kind_word(kind), filters.kinds.contains(&kind), kind, |f| &mut f.kinds);
            }
        }
        Group::Cost => {
            for cost in 0..=10i8 {
                let text = if cost == 10 { "10+".to_owned() } else { cost.to_string() };
                chip_of(p, &text, filters.costs.contains(&cost), cost, |f| &mut f.costs);
            }
        }
        Group::Counter => {
            for counter in COUNTERS {
                let text = if counter == 0 { "none".to_owned() } else { format!("+{counter}") };
                chip_of(p, &text, filters.counters.contains(&counter), counter, |f| &mut f.counters);
            }
        }
        Group::Keyword => {
            for keyword in Keyword::ALL {
                chip_of(p, keyword.label(), filters.keywords.contains(&keyword), keyword, |f| &mut f.keywords);
            }
        }
        Group::Archetype => {
            let found = plain(&f.ui.find);
            let of: Vec<&String> = f.ui.catalog.types.iter().filter(|t| plain(t).contains(&found)).collect();
            for name in of.iter().take(MOST_CHIPS) {
                chip_of(p, name, filters.archetypes.contains(name), (*name).clone(), |f| &mut f.archetypes);
            }
            if of.len() > MOST_CHIPS {
                p.spawn(label(&format!("{} more: type in the box to find them", of.len() - MOST_CHIPS)));
            }
            for name in filters.archetypes.iter().filter(|a| !of.contains(a)) {
                chip_of(p, name, true, name.clone(), |f| &mut f.archetypes);
            }
        }
        Group::Set => {
            let found = plain(&f.ui.find);
            for name in f.ui.catalog.sets.iter().filter(|s| plain(s).contains(&found)).take(MOST_CHIPS) {
                chip_of(p, name, filters.sets.contains(name), name.clone(), |f| &mut f.sets);
            }
        }
        Group::Power => {
            for power in POWERS {
                chip_of(p, &power.to_string(), filters.powers.contains(&power), power, |f| &mut f.powers);
            }
        }
        Group::More => {
            p.spawn(label("Attribute"));
            for name in ATTRIBUTES {
                chip_of(p, name, filters.attributes.iter().any(|a| a == name), name.to_owned(), |f| &mut f.attributes);
            }
            p.spawn(label("Block"));
            for block in BLOCKS {
                chip_of(p, &block_label(block), filters.blocks.contains(&block), block, |f| &mut f.blocks);
            }
            p.spawn(label("Show"));
            chip_flag(p, "Works already", filters.working_only, |f| &mut f.working_only);
            chip_flag(p, "Show banned", filters.show_banned, |f| &mut f.show_banned);
        }
    }
}

/// The filter buttons in one row, each with how many of its choices are on, the panel of the one
/// that is open, and Clear.
fn chips(c: &mut ChildSpawnerCommands, f: &Facts) {
    let filters = &f.ui.filters;
    for group in Group::ALL {
        let on = filters.on(group);
        let label = if on > 0 { format!("{} ({on})", group.label()) } else { group.label().to_owned() };
        let open = f.ui.panel == Some(group);
        c.spawn(Node { flex_shrink: 0.0, ..default() }).with_children(|w| {
            menu_button(w, f, label, on > 0 || open, FilterButton(group), move |ui| {
                ui.panel = if ui.panel == Some(group) { None } else { Some(group) };
                ui.panel_scroll = 0.0;
                ui.find.clear();
                ui.push_find = true;
            });
            if open {
                let wide = matches!(group, Group::Archetype | Group::Set);
                w.spawn((
                    FilterPanel,
                    Node {
                        position_type: PositionType::Absolute,
                        top: percent(100),
                        left: px(0),
                        width: px(if wide { 480.0 } else { 380.0 }),
                        max_height: px(300),
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::FlexStart,
                        column_gap: px(4),
                        row_gap: px(4),
                        padding: UiRect::all(px(8)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(4)),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollArea,
                    FitBox(300.0),
                    BorderColor::all(style::MUTED),
                    BackgroundColor(style::MENU),
                    GlobalZIndex(30),
                ))
                .with_children(|p| panel_chips(p, f, group));
            }
        });
    }
    let base = base_of(&f.draft.list, f.db);
    let n = filters.user_set(&base);
    c.spawn((
        style::small_button(if n > 0 { format!("Clear ({n})") } else { "Clear".to_owned() }, Look::Plain),
        observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
            out.write(DeckCommand::ClearFilters);
        }),
    ));
}

/// The line above the search box: the Leader and why the list is as long as it is, how many cards
/// work, and a hint for the first cards.
fn counts(c: &mut ChildSpawnerCommands, f: &Facts) {
    let found = &f.ui.catalog;
    let leader = leader_idx(&f.draft.list, f.db);
    c.spawn(Node { justify_content: JustifyContent::SpaceBetween, column_gap: px(16), ..default() }).with_children(|row| {
        row.spawn(style::text(deck_find::leader_line(&f.ctx, leader, f.draft.list.format), style::SMALL, style::TEXT));
        let mut line = format!("{} of {} cards work", grouped(found.works_all), grouped(found.total));
        if leader.is_none() {
            line += &format!("  \u{b7}  {} Leaders, {} work", grouped(found.fit), grouped(found.fit_works));
        } else {
            line += &format!("  \u{b7}  {} fit this Leader, {} of them work", grouped(found.fit), grouped(found.fit_works));
        }
        row.spawn(style::text(line, style::SMALL, style::MUTED));
    });
    if leader.is_some() && count_of(&f.draft.list) == 0 {
        c.spawn(style::text(
            "Click a card to add 1. Shift+click adds up to 4. In your deck, click takes 1 out and Shift+click takes them all out. Right click reads a card.",
            style::SMALL,
            style::WARNING,
        ));
    }
}

fn found_count(c: &mut ChildSpawnerCommands, f: &Facts) {
    let n = f.ui.catalog.shown.len();
    c.spawn(style::text(format!("{} card{}", grouped(n), if n == 1 { "" } else { "s" }), style::BODY, style::TEXT));
}

fn sort_menu(c: &mut ChildSpawnerCommands, f: &Facts) {
    let sort = f.ui.filters.sort;
    dropdown(
        c,
        f,
        Menu::Sort,
        format!("Sort: {}", sort.label()),
        false,
        true,
        Sort::ALL.into_iter().map(|s| (s.label().to_owned(), s == sort, DropAction::Sort(s))).collect(),
    );
}

fn leader_block(c: &mut ChildSpawnerCommands, f: &Facts, art: Option<&mut CardArt>, marked: &Marked) {
    let leader = leader_idx(&f.draft.list, f.db);
    let unknown = f.draft.list.leader.as_deref().filter(|id| f.db.idx(id).is_none());
    c.spawn(Node { column_gap: px(10), flex_shrink: 0.0, ..default() }).with_children(|row| {
        match leader {
            Some(card) => {
                let def = f.db.def(card);
                card_grid::spawn_cell(
                    row,
                    art,
                    &Cell {
                        def,
                        card,
                        width: LEADER_CELL,
                        role: Role::Leader,
                        idle: false,
                        banned: banned(def, f.draft.list.format, f.db),
                        misfit: false,
                        caption: false,
                        cost: false,
                        count: None,
                        words: false,
                        marked: marked.has(&def.id),
                    },
                );
            }
            None => {
                row.spawn((
                    Node {
                        width: px(LEADER_CELL),
                        height: px(card_h(LEADER_CELL)),
                        flex_shrink: 0.0,
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(4)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(style::WARNING),
                    children![style::centered(unknown.unwrap_or("Leader"), style::SMALL, style::WARNING)],
                ));
            }
        }
        row.spawn(Node { flex_grow: 1.0, flex_basis: px(0), min_width: px(0), ..column(3.0) }).with_children(|t| {
            if let Some(card) = leader {
                let def = f.db.def(card);
                t.spawn(style::text("Leader", style::SMALL, style::MUTED));
                t.spawn(style::text(def.name.clone(), style::BODY, style::TEXT));
                let colors: Vec<&str> = def.colors.iter().map(|c| color_word(*c)).collect();
                t.spawn(style::text(
                    format!("{} \u{b7} Life {} \u{b7} Power {}", colors.join("/"), def.life, def.power),
                    style::TINY,
                    style::MUTED,
                ));
            } else if let Some(id) = unknown {
                t.spawn(style::text(format!("{id} isn't in the card list"), style::SMALL, style::WARNING));
            } else {
                t.spawn(style::text("Pick a Leader in the list below.", style::SMALL, style::WARNING));
            }
            if f.draft.list.leader.is_some() {
                t.spawn((
                    style::small_button("Change Leader", Look::Plain),
                    observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                        out.write(DeckCommand::ClearLeader);
                    }),
                ));
            }
            t.spawn((
                style::small_button("Clear deck", Look::Plain),
                observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                    out.write(DeckCommand::Clear);
                }),
            ));
        });
    });
}

/// The deck's cards by kind, each kind in its own column with its own rows of small pictures,
/// cheapest first.
fn deck_rows(c: &mut ChildSpawnerCommands, f: &Facts, mut art: Option<&mut CardArt>, marked: &Marked) {
    let leader = leader_idx(&f.draft.list, f.db).map(|i| f.db.def(i));
    let format = f.draft.list.format;
    let known: Vec<(CardIdx, u8)> =
        f.draft.list.cards.iter().filter_map(|(id, n)| f.db.idx(id).map(|i| (i, *n))).filter(|(_, n)| *n > 0).collect();
    let totals = totals(&f.draft.list, f.db);
    let section = |grow: f32| Node {
        flex_grow: grow,
        flex_basis: px(0),
        min_width: px(DECK_CELL + 8.0),
        ..column(4.0)
    };
    let wrap = || Node { flex_wrap: FlexWrap::Wrap, column_gap: px(6), row_gap: px(6), width: percent(100), ..default() };
    for (title, kind, n, grow) in [
        ("Characters", CardKind::Character, totals.kinds[0], 8.0),
        ("Events", CardKind::Event, totals.kinds[1], 3.0),
        ("Stages", CardKind::Stage, totals.kinds[2], 2.0),
    ] {
        let mut of: Vec<(CardIdx, u8)> = known.iter().copied().filter(|(i, _)| f.db.def(*i).kind == kind).collect();
        if of.is_empty() {
            continue;
        }
        of.sort_by_key(|(i, _)| (f.db.def(*i).cost, f.db.def(*i).id.clone()));
        c.spawn(section(grow)).with_children(|col| {
            col.spawn(style::text(format!("{title} {n}"), style::BODY, style::TEXT));
            col.spawn(wrap()).with_children(|row| {
                for (card, n) in of {
                    let def = f.db.def(card);
                    card_grid::spawn_cell(
                        row,
                        art.as_deref_mut(),
                        &Cell {
                            def,
                            card,
                            width: DECK_CELL,
                            role: Role::Deck,
                            idle: leader.is_some_and(|l| idle_under(l, def)),
                            banned: banned(def, format, f.db),
                            misfit: leader.is_some_and(|l| !fits_leader(l, def, format, f.db)),
                            caption: false,
                            cost: true,
                            count: Some(n),
                            words: false,
                            marked: marked.has(&def.id),
                        },
                    );
                }
            });
        });
    }
    let unknown: Vec<&(String, u8)> =
        f.draft.list.cards.iter().filter(|(id, n)| *n > 0 && f.db.idx(id).is_none()).collect();
    if !unknown.is_empty() {
        let n: u32 = unknown.iter().map(|(_, n)| u32::from(*n)).sum();
        c.spawn(section(2.0)).with_children(|col| {
            col.spawn(style::text(format!("Not in the card list {n}"), style::BODY, style::TEXT));
            col.spawn(wrap()).with_children(|row| {
                for (id, n) in unknown {
                    row.spawn((
                        Node {
                            width: px(DECK_CELL),
                            height: px(card_h(DECK_CELL)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(3)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderColor::all(style::MUTED),
                        children![style::centered(format!("{id}\n\u{d7}{n}"), style::TINY, style::MUTED)],
                    ));
                }
            });
        });
    }
}

fn bars(c: &mut ChildSpawnerCommands, f: &Facts) {
    let t = totals(&f.draft.list, f.db);
    if t.kinds.iter().sum::<u32>() == 0 {
        return;
    }
    let leader = leader_idx(&f.draft.list, f.db).map(|i| f.db.def(i));
    let idle = leader.is_some_and(|l| {
        f.draft.list.cards.iter().filter_map(|(id, _)| f.db.idx(id)).any(|i| idle_under(l, f.db.def(i)))
    });
    let banned_in = f
        .draft
        .list
        .cards
        .iter()
        .filter_map(|(id, n)| f.db.idx(id).filter(|_| *n > 0))
        .any(|i| banned(f.db.def(i), f.draft.list.format, f.db));
    let marks = [
        (!f.unplayable.is_empty(), Ribbon::NotWorking),
        (f.misfit_copies > 0, Ribbon::Misfit),
        (banned_in, Ribbon::Banned),
        (idle, Ribbon::Idle),
    ];
    if marks.iter().any(|(show, _)| *show) {
        c.spawn(Node { column_gap: px(14), row_gap: px(2), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|legend| {
            for (_, mark) in marks.into_iter().filter(|(show, _)| *show) {
                legend.spawn(Node { column_gap: px(5), align_items: AlignItems::Center, ..default() }).with_children(|l| {
                    l.spawn((
                        Node { width: px(18), height: px(card_grid::STRIP), ..default() },
                        BackgroundColor(mark.fill()),
                        Outline::new(px(1), px(0), style::MUTED),
                    ));
                    l.spawn(style::text(mark.words(), style::TINY, style::MUTED));
                });
            }
        });
    }
    c.spawn(style::text("Cost", style::SMALL, style::MUTED));
    let most = t.cost.iter().copied().max().unwrap_or(1).max(1) as f32;
    c.spawn(Node { align_items: AlignItems::FlexEnd, column_gap: px(2), ..default() }).with_children(|h| {
        for (cost, n) in t.cost.iter().enumerate() {
            h.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(2), width: px(24), ..default() })
                .with_children(|col| {
                    col.spawn(style::text(if *n > 0 { n.to_string() } else { String::new() }, style::TINY, style::TEXT));
                    col.spawn((
                        Node { width: px(16), height: px((*n as f32 / most * 40.0).max(1.0)), ..default() },
                        BackgroundColor(if *n > 0 { style::MINE } else { style::BUTTON }),
                    ));
                    col.spawn(style::text(
                        if cost == 10 { "10+".to_owned() } else { cost.to_string() },
                        style::TINY,
                        style::MUTED,
                    ));
                });
        }
    });
    c.spawn(style::text(
        format!("Counter   +1000: {}    +2000: {}    none: {}", t.counter[0], t.counter[1], t.counter[2]),
        style::SMALL,
        style::TEXT,
    ));
}

// ---------------------------------------------------------------------------------------------
// The list of decks.

fn list_view(c: &mut ChildSpawnerCommands, f: &Facts, mut art: Option<&mut CardArt>) {
    c.spawn(style::text("Decks", style::TITLE, style::TEXT));
    c.spawn(Node { column_gap: px(12), ..default() }).with_children(|row| {
        row.spawn((
            style::button("New deck", Look::Chosen),
            observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                out.write(DeckCommand::Open(None));
            }),
        ));
        row.spawn((
            style::button("Back", Look::Plain),
            observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                out.write(DeckCommand::Close);
            }),
        ));
    });
    for unsaved in f.ui.offers.iter().take(MOST_OFFERS) {
        let at = unsaved.at.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let time = crate::past_games::local_time(at);
        let (open, throw) = (unsaved.id.clone(), unsaved.id.clone());
        c.spawn((
            Node { align_items: AlignItems::Center, column_gap: px(12), padding: UiRect::axes(px(12), px(8)), ..default() },
            BackgroundColor(Color::srgb(0.30, 0.16, 0.10)),
        ))
        .with_children(|line| {
            line.spawn(style::text(
                format!("Unsaved changes to {} from {:02}:{:02}", unsaved.name, time.hour, time.minute),
                style::BODY,
                style::TEXT,
            ));
            line.spawn(answer_button("Open", Look::Chosen, DeckCommand::OpenUnsaved(open)));
            line.spawn(answer_button("Throw away", Look::Plain, DeckCommand::ThrowAwayUnsaved(throw)));
        });
    }
    for (file, why) in &f.ui.unreadable {
        c.spawn(style::text(
            format!("The unsaved changes in decks/mine/.unsaved/{file} can't be read: {why}"),
            style::SMALL,
            style::WARNING,
        ));
    }
    if f.ui.offers.len() > MOST_OFFERS {
        c.spawn(style::text(format!("and {} more", f.ui.offers.len() - MOST_OFFERS), style::BODY, style::MUTED));
    }
    if let Some(notice) = &f.ui.notice {
        c.spawn(style::text(notice.clone(), style::BODY, style::WARNING));
    }
    for (source, title) in [
        (Source::Mine, "Your decks"),
        (Source::Training, "Training decks"),
        (Source::Sim, "In the sim's own deck folder (only read)"),
    ] {
        let of: Vec<&Entry> = f.ui.entries.iter().filter(|e| e.source == source).collect();
        if of.is_empty() && source != Source::Mine {
            continue;
        }
        c.spawn(style::text(title, style::HEADING, style::TEXT));
        if of.is_empty() {
            c.spawn(style::text(
                "You haven't saved a deck yet. Click New deck, pick a Leader, then click cards to add them.",
                style::BODY,
                style::MUTED,
            ));
        }
        for entry in of {
            deck_row(c, f, entry, art.as_deref_mut());
        }
    }
}

/// A deck in the list: its Leader's small picture and name, how many cards, its format, and
/// whether it can be played or why not.
fn deck_row(c: &mut ChildSpawnerCommands, f: &Facts, entry: &Entry, art: Option<&mut CardArt>) {
    let name = entry.name.clone();
    let source = entry.source;
    let leader = leader_idx(&entry.list, f.db);
    c.spawn(Node { align_items: AlignItems::Center, column_gap: px(12), flex_wrap: FlexWrap::Wrap, ..default() })
        .with_children(|row| {
            match leader {
                Some(card) => card_grid::spawn_cell(
                    row,
                    art,
                    &Cell {
                        def: f.db.def(card),
                        card,
                        width: THUMB,
                        role: Role::Thumb,
                        idle: false,
                        banned: false,
                        misfit: false,
                        caption: false,
                        cost: false,
                        count: None,
                        words: false,
                        marked: false,
                    },
                ),
                None => {
                    row.spawn((
                        Node {
                            width: px(THUMB),
                            height: px(card_h(THUMB)),
                            flex_shrink: 0.0,
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BorderColor::all(style::MUTED),
                    ));
                }
            }
            row.spawn(Node { width: px(NAME_COLUMN), flex_shrink: 0.0, overflow: Overflow::clip(), ..default() }).with_child((
                style::button(name.clone(), Look::Plain),
                observe(move |_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                    out.write(match source {
                        Source::Sim => DeckCommand::OpenSim(name.clone()),
                        Source::Training => DeckCommand::OpenTraining(name.clone()),
                        Source::Mine => DeckCommand::Open(Some(name.clone())),
                    });
                }),
            ));
            let leader_name = leader.map_or_else(|| "No Leader".to_owned(), |l| f.db.def(l).name.clone());
            row.spawn(Node { width: px(190), flex_shrink: 0.0, overflow: Overflow::clip(), ..default() })
                .with_child(style::text(leader_name, style::SMALL, style::TEXT));
            row.spawn(Node { width: px(48), flex_shrink: 0.0, ..default() })
                .with_child(style::text(format!("{}/{DECK_SIZE}", count_of(&entry.list)), style::SMALL, style::TEXT));
            row.spawn(Node { width: px(80), flex_shrink: 0.0, ..default() }).with_child(style::text(
                match entry.list.format {
                    DeckFormat::Standard => "Standard",
                    DeckFormat::Unlimited => "Unlimited",
                },
                style::SMALL,
                style::MUTED,
            ));
            row.spawn(Node { width: px(110), flex_shrink: 0.0, ..default() }).with_child(style::text(
                if source == Source::Mine { "" } else { "Opens as a copy" },
                style::SMALL,
                style::MUTED,
            ));
            match &entry.refusal {
                Some(why) => row.spawn(style::text(why.clone(), style::SMALL, style::WARNING)),
                None => row.spawn(style::text("Ready to play", style::SMALL, Color::srgb(0.45, 0.80, 0.52))),
            };
        });
}

// ---------------------------------------------------------------------------------------------
// The large view and the questions.

fn overlays_of(commands: &mut Commands, f: &Facts, art: Option<&mut CardArt>) {
    if f.ui.menu.is_some() || f.ui.panel.is_some() {
        commands.spawn((
            Overlay,
            Button,
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            GlobalZIndex(20),
            observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                out.write(DeckCommand::No);
            }),
        ));
    }
    if let Some(card) = f.ui.reader {
        reader(commands, f, card, art);
    }
    if let Some(dialog) = &f.ui.dialog {
        dialog_of(commands, dialog);
    }
}

fn reader(commands: &mut Commands, f: &Facts, card: CardIdx, art: Option<&mut CardArt>) {
    let def = f.db.def(card);
    let mut detail = optcg_play::detail::card_detail(f.db, card);
    crate::printed_text::with_printed(&mut detail, def, Some(f.ctx.printed));
    let picture = art.and_then(|a| a.full(&def.id));
    let size = Vec2::new(300.0, 419.0);
    commands
        .spawn((
            Overlay,
            DeckReader(card),
            Button,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(16),
                ..default()
            },
            BackgroundColor(style::BARRIER),
            GlobalZIndex(40),
            observe(|_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                out.write(DeckCommand::Close);
            }),
        ))
        .with_children(|r| {
            match picture {
                Some(picture) => {
                    r.spawn((
                        ImageNode::new(picture),
                        Node {
                            width: px(size.x),
                            height: px(size.y),
                            flex_shrink: 0.0,
                            border_radius: BorderRadius::all(px(12)),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                }
                None => {
                    r.spawn((
                        Node {
                            width: px(size.x),
                            height: px(size.y),
                            flex_shrink: 0.0,
                            border_radius: BorderRadius::all(px(12)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(style::CARD_FACE),
                        Pickable::IGNORE,
                        children![style::centered(
                            format!("{}\n{}", detail.name, detail.id),
                            style::HEADING,
                            style::MUTED
                        )],
                    ));
                }
            }
            r.spawn((
                Node {
                    width: px(380),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    padding: UiRect::all(px(14)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(style::PANEL),
                Pickable::IGNORE,
            ))
            .with_children(|t| {
                let line = |t: &mut ChildSpawnerCommands, text: String, color: Color| {
                    t.spawn((style::text(text, style::SMALL, color), Pickable::IGNORE));
                };
                t.spawn((style::text(detail.name.clone(), style::HEADING, style::TEXT), Pickable::IGNORE));
                line(t, format!("{} \u{b7} {}", detail.kind, detail.id), style::MUTED);
                let mut numbers = vec![format!("Cost {}", detail.cost)];
                if detail.power > 0 {
                    numbers.push(format!("Power {}", detail.power));
                }
                if detail.counter > 0 {
                    numbers.push(format!("Counter +{}", detail.counter));
                }
                line(t, numbers.join(" \u{b7} "), style::TEXT);
                line(t, detail.colors.join(" / "), style::MUTED);
                if !detail.types.is_empty() {
                    line(t, detail.types.join(" / "), style::MUTED);
                }
                if !works(def) {
                    line(t, "Not working yet: the engine can't play this card yet.".to_owned(), style::WARNING);
                }
                if !detail.effect.is_empty() {
                    line(t, detail.effect.clone(), style::TEXT);
                }
                if !detail.trigger.is_empty() {
                    line(t, detail.trigger.clone(), style::TEXT);
                }
            });
        });
}

fn dialog_of(commands: &mut Commands, dialog: &Dialog) {
    let (title, body, unread, yes, no): (String, String, Option<&Vec<String>>, Option<&str>, &str) = match dialog {
        Dialog::Pasted { list, unread, replaces: true } => (
            "Replace this deck with the pasted list?".to_owned(),
            format!("The pasted list has {} cards. Your deck stays as it is until you say yes.", count_of(list)),
            Some(unread),
            Some("Replace deck"),
            "Keep my deck",
        ),
        Dialog::Pasted { unread, .. } => (
            "No cards were read".to_owned(),
            "Your deck stays as it is.".to_owned(),
            Some(unread),
            None,
            "OK",
        ),
        Dialog::Unread(lines) => ("Some lines aren't in your deck".to_owned(), String::new(), Some(lines), None, "OK"),
        Dialog::Delete { name, unsaved_as: None, file_as } => (
            format!("Delete {name}?"),
            format!(
                "It moves to decks/mine/deleted/{file_as}, and the list won't show it any more. You can move the file back by hand."
            ),
            None,
            Some("Delete deck"),
            "Keep deck",
        ),
        Dialog::Delete { name, unsaved_as: Some(unsaved_as), file_as } => (
            format!("Delete {name}?"),
            format!(
                "Its file moves to decks/mine/deleted/{file_as} as it is on disk, and your unsaved changes go to decks/mine/deleted/{unsaved_as}. The list won't show the deck any more. You can move the files back by hand."
            ),
            None,
            Some("Delete deck"),
            "Keep deck",
        ),
        Dialog::Leave => (
            "Leave without saving?".to_owned(),
            "This deck has changes that aren't saved.".to_owned(),
            None,
            Some("Leave"),
            "Keep editing",
        ),
        Dialog::Overwrite(name, _) => (
            format!("A deck named {name} is already saved."),
            "Replace it with this deck?".to_owned(),
            None,
            Some("Replace"),
            "Cancel",
        ),
        Dialog::Changed { file, name, taken: true, .. } => (
            format!("{file} was changed outside this app, and a deck named {name} is already saved."),
            format!("Replace both: yours takes the name {name}, and the files of {file} and of the old {name} are kept in decks/mine/deleted/. Or save yours as a copy."),
            None,
            Some("Replace"),
            "Cancel",
        ),
        Dialog::Changed { file, .. } => (
            format!("{file} was changed outside this app. Replace it, or save yours as a copy?"),
            String::new(),
            None,
            Some("Replace"),
            "Cancel",
        ),
        Dialog::Say(words) => (words.clone(), String::new(), None, None, "OK"),
    };
    let extra = matches!(dialog, Dialog::Changed { .. }).then_some("Save as copy");
    commands
        .spawn((
            Overlay,
            DeckDialog,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(style::BARRIER),
            GlobalZIndex(50),
        ))
        .with_children(|barrier| {
            barrier
                .spawn((
                    Node {
                        width: px(560),
                        max_height: percent(80),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(10),
                        padding: UiRect::all(px(20)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(8)),
                        ..default()
                    },
                    BorderColor::all(style::MUTED),
                    BackgroundColor(style::PANEL),
                ))
                .with_children(|d| {
                    d.spawn(style::text(title, style::HEADING, style::TEXT));
                    if !body.is_empty() {
                        d.spawn(style::text(body, style::BODY, style::MUTED));
                    }
                    if let Some(lines) = unread.filter(|l| !l.is_empty()) {
                        d.spawn(style::text("These lines weren't read:", style::BODY, style::TEXT));
                        d.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                max_height: px(280),
                                flex_shrink: 1.0,
                                min_height: px(0),
                                padding: UiRect::all(px(8)),
                                overflow: Overflow::scroll_y(),
                                border_radius: BorderRadius::all(px(4)),
                                ..default()
                            },
                            ScrollArea,
                            BackgroundColor(style::BACKGROUND),
                        ))
                        .with_children(|list| {
                            for line in lines {
                                list.spawn(style::text(line.clone(), style::SMALL, style::TEXT));
                            }
                        });
                    }
                    d.spawn(Node { column_gap: px(10), flex_shrink: 0.0, ..default() }).with_children(|row| {
                        if let Some(yes) = yes {
                            row.spawn(answer_button(yes, Look::Chosen, DeckCommand::Yes));
                        }
                        if let Some(extra) = extra {
                            row.spawn(answer_button(extra, Look::Plain, DeckCommand::SaveAsCopy));
                        }
                        row.spawn(answer_button(no, if yes.is_some() { Look::Plain } else { Look::Chosen }, DeckCommand::No));
                    });
                });
        });
}

/// A button of a question or of an offer. It notes where and when the pointer clicked, so the second click of a
/// double click doesn't go through to the card behind the question, or press the next button that
/// slides under the pointer.
fn answer_button(label: &str, look: Look, command: DeckCommand) -> impl Bundle {
    (
        style::button(label.to_owned(), look),
        observe(
            move |_: On<Activate>,
                  time: Res<Time<Real>>,
                  pointers: Query<(&PointerId, &PointerLocation)>,
                  mut last: ResMut<LastClick>,
                  mut out: MessageWriter<DeckCommand>| {
                let (now, at) = (time.elapsed_secs(), card_grid::mouse_at(&pointers));
                if last.follows_an_answer(now, at) {
                    return;
                }
                last.answered(now, at);
                out.write(command.clone());
            },
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clipboard_gives_text_or_one_plain_line() {
        assert_eq!(clipboard_text(Some(Ok("1xOP09-081\n".to_owned()))), Ok("1xOP09-081\n".to_owned()));
        let none = Err("the clipboard has no text.".to_owned());
        assert_eq!(clipboard_text(Some(Ok(String::new()))), none, "empty");
        assert_eq!(clipboard_text(Some(Err(ClipboardError::ContentNotAvailable))), none, "a picture, or nothing");
        assert_eq!(clipboard_text(None), none);
        let refused = clipboard_text(Some(Err(ClipboardError::ClipboardOccupied))).expect_err("refused");
        assert!(refused.starts_with("the clipboard can't be read (") && !refused.contains('\n'), "{refused}");
    }
}
