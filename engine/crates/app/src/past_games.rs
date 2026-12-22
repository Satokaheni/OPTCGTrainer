//! Past games: every saved game in the playtests folder, read once and listed, each with a Replay
//! button. The files are read again only when they changed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use optcg_play::playtest::{CopiedFrom, Playtest};
use optcg_play::replay::{GameSummary, PastGame, newest_first, past_game};

use crate::style::{self, Look};
use crate::picks::name_in_a_game;
use crate::{Library, Screen, StartNotice, UiCommand};

pub struct PastGamesPlugin;

impl Plugin for PastGamesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PastCache>()
            .init_resource::<PastGames>()
            .add_systems(OnEnter(Screen::PastGames), open)
            .add_systems(OnExit(Screen::PastGames), close)
            .add_systems(
                Update,
                (keys, remember_scroll, redraw, restore_scroll).chain().run_if(in_state(Screen::PastGames)),
            );
    }
}

/// The column of Past games rows, one child per file.
#[derive(Component)]
pub struct PastList;

#[derive(Component)]
struct PageRoot;

/// The scrolling part of the page.
#[derive(Component)]
struct Scrolled;

/// The saved games as of the last visit, newest first, and how far the list was scrolled: a replay
/// that closes comes back to the list where it was.
#[derive(Resource, Default)]
pub(crate) struct PastGames {
    games: Vec<PastGame>,
    scrolled: f32,
    /// The next visit starts at the top, as one from Play vs AI does.
    fresh: bool,
    /// The page was drawn again and its list should be scrolled back to `scrolled`.
    restore: bool,
}

impl PastGames {
    /// The next visit shows the list from its top. A visit after a replay closes doesn't call this.
    pub(crate) fn start_over(&mut self) {
        self.fresh = true;
    }
}

/// What was read from each file, with the file's length and modified time when it was read. A
/// visit reads again only a file that is new or whose length or modified time is not what it was.
#[derive(Resource, Default)]
pub(crate) struct PastCache(HashMap<PathBuf, Seen>);

struct Seen {
    len: u64,
    modified: Option<SystemTime>,
    game: PastGame,
}

/// One file of Past games, read with the card set it was played with. A file that doesn't load, or
/// whose set doesn't, is read with the current set, which says why.
fn past_game_of(path: &Path, library: &Library) -> PastGame {
    let own = Playtest::load(path).ok().and_then(|playtest| library.sets.for_saved(&playtest.saved.cards_version).ok());
    past_game(path, own.as_ref().unwrap_or(&library.db))
}

/// The `*.json` files directly in `dir`, newest game first, and how many of them were read
/// (not taken from `cache`).
pub(crate) fn refresh(cache: &mut PastCache, dir: &Path, library: &Library) -> (Vec<PastGame>, usize) {
    let mut kept = HashMap::new();
    let mut read = 0;
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    for entry in entries {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let (len, modified) = (meta.len(), meta.modified().ok());
        let seen = match cache.0.remove(&path) {
            Some(seen) if seen.len == len && modified.is_some() && seen.modified == modified => seen,
            _ => {
                read += 1;
                Seen { len, modified, game: past_game_of(&path, library) }
            }
        };
        kept.insert(path, seen);
    }
    cache.0 = kept;
    let mut games: Vec<PastGame> = cache.0.values().map(|seen| seen.game.clone()).collect();
    newest_first(&mut games);
    (games, read)
}

/// Reads the games again, and starts at the top unless a replay has just closed.
fn open(library: Res<Library>, mut cache: ResMut<PastCache>, mut past: ResMut<PastGames>, mut notice: ResMut<StartNotice>) {
    past.games = refresh(&mut cache, &library.playtests_dir, &library).0;
    if std::mem::take(&mut past.fresh) {
        past.scrolled = 0.0;
        notice.0 = None;
    }
    past.restore = true;
}

fn close(mut commands: Commands, roots: Query<Entity, With<PageRoot>>, mut notice: ResMut<StartNotice>) {
    // A failure belongs to this page: the page before doesn't show it.
    notice.0 = None;
    for root in &roots {
        commands.entity(root).despawn();
    }
}

fn keys(keys: Option<Res<ButtonInput<KeyCode>>>, mut screen: ResMut<NextState<Screen>>) {
    if keys.is_some_and(|keys| keys.just_pressed(KeyCode::Escape)) {
        screen.set(Screen::VsAi);
    }
}

fn remember_scroll(list: Query<&ScrollPosition, With<Scrolled>>, mut past: ResMut<PastGames>) {
    if let Ok(at) = list.single()
        && !past.restore
        && (past.scrolled - at.y).abs() > 0.5
    {
        past.scrolled = at.y;
    }
}

fn restore_scroll(mut list: Query<(&mut ScrollPosition, &ComputedNode), With<Scrolled>>, mut past: ResMut<PastGames>) {
    if !past.restore {
        return;
    }
    let Ok((mut at, node)) = list.single_mut() else { return };
    if node.size().y <= 0.0 {
        return;
    }
    at.y = past.scrolled;
    past.restore = false;
}

fn redraw(
    mut commands: Commands,
    past: Res<PastGames>,
    library: Res<Library>,
    notice: Res<StartNotice>,
    roots: Query<Entity, With<PageRoot>>,
) {
    if !(roots.is_empty() || notice.is_changed()) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    commands
        .spawn((
            PageRoot,
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                min_height: px(0),
                padding: UiRect::all(px(32)),
                row_gap: px(18),
                ..default()
            },
            BackgroundColor(style::BACKGROUND),
        ))
        .with_children(|root| {
            root.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), flex_shrink: 0.0, ..default() }).with_children(|bar| {
                bar.spawn((
                    style::button("Back", Look::Plain),
                    observe(|_: On<Activate>, mut screen: ResMut<NextState<Screen>>| screen.set(Screen::VsAi)),
                ));
                bar.spawn(style::text("Past games", style::TITLE, style::TEXT));
            });
            if let Some(notice) = &notice.0 {
                root.spawn(style::text(notice.clone(), style::BODY, style::WARNING));
            }
            if past.games.is_empty() {
                root.spawn(style::text("No games yet.", style::BODY, style::MUTED));
                return;
            }
            root.spawn(Node { flex_grow: 1.0, min_height: px(0), column_gap: px(8), ..default() }).with_children(|beside| {
                let area = beside
                    .spawn((
                        Scrolled,
                        Node {
                            flex_direction: FlexDirection::Column,
                            flex_grow: 1.0,
                            min_width: px(0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ScrollPosition(Vec2::new(0.0, past.scrolled)),
                        bevy::ui_widgets::ScrollArea,
                    ))
                    .with_children(|area| {
                        area.spawn((PastList, table())).with_children(|list| {
                            for (row, game) in past.games.iter().enumerate() {
                                past_row(list, row, game, &library);
                            }
                        });
                    })
                    .id();
                beside.spawn(crate::panel::scrollbar(area));
            });
        });
}

/// The columns of the table: the date, the decks, the result, the moves, the flags and where a
/// copy came from, how far a replay reaches, and the Replay button.
const COLUMNS: u16 = 7;

/// A cell of the table: the row of the game, counted from the newest, and the column.
#[derive(Component)]
pub struct PastCell {
    pub row: usize,
    pub column: usize,
}

/// One saved game, as a row of the table: its cells are children of the table, which lays them
/// out so that every column lines up. A game that won't load has its words across the table and
/// no button, and one that won't deal says why across the columns of the warning and the button.
fn past_row(list: &mut ChildSpawnerCommands, row: usize, game: &PastGame, library: &Library) {
    let text = |list: &mut ChildSpawnerCommands, column: usize, words: String, color: Color, span: u16| {
        list.spawn((
            PastCell { row, column },
            style::text(words, style::BODY, color),
            TextLayout::no_wrap(),
            Node { grid_column: GridPlacement::span(span), ..default() },
        ));
    };
    let summary = match &game.read {
        Ok(summary) => summary,
        Err(reason) => {
            text(list, 0, format!("{}: can't be read: {}", game.file, one_line(reason)), style::MUTED, COLUMNS);
            return;
        }
    };
    let ink = if summary.fits.is_ok() { style::TEXT } else { style::MUTED };
    for (column, words) in cells(summary, library).into_iter().enumerate() {
        if words.is_empty() {
            list.spawn((PastCell { row, column }, Node::default()));
        } else {
            text(list, column, words, ink, 1);
        }
    }
    match &summary.fits {
        Err(reason) => {
            text(list, 5, format!("can't be replayed: {}", one_line(reason)), style::MUTED, 2);
            return;
        }
        Ok(fits) if *fits < summary.moves => text(list, 5, format!("replays to move {fits}"), style::WARNING, 1),
        Ok(_) => {
            list.spawn((PastCell { row, column: 5 }, Node::default()));
        }
    }
    let path = game.path.clone();
    list.spawn((
        PastCell { row, column: 6 },
        style::button("Replay", Look::Plain),
        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(UiCommand::OpenReplay(path.clone()));
        }),
    ));
}

/// What the first five cells of a row say, an empty string for a cell with nothing: the date, the
/// decks as the page names them, the result, the moves, and the flags with where a copy came from.
fn cells(summary: &GameSummary, library: &Library) -> [String; 5] {
    let [mine, bots] = &summary.deck_names;
    let moves = match summary.moves {
        1 => "1 move".to_owned(),
        n => format!("{n} moves"),
    };
    let mut extras = Vec::new();
    match summary.flags {
        0 => {}
        1 => extras.push("1 flag".to_owned()),
        n => extras.push(format!("{n} flags")),
    }
    if let Some(CopiedFrom { file, at, flag }) = &summary.copied_from {
        extras.push(if *flag { format!("Flag copy of {file} at move {at}") } else { format!("Played on from {file} at move {at}") });
    }
    [
        date_words(&local_time(summary.started_unix)),
        format!("{} vs {}", name_in_a_game(library, mine), name_in_a_game(library, bots)),
        plain_result(summary.result.as_deref()),
        moves,
        extras.join(SEPARATOR),
    ]
}

const SEPARATOR: &str = " · ";

/// A result as the page says it: "AI" where a saved file says "the bot". The file keeps its words.
fn plain_result(result: Option<&str>) -> String {
    match result {
        None => "Unfinished".to_owned(),
        Some(words) => words.replace("the bot", "the AI").replace("The bot", "The AI"),
    }
}

/// A reason on one line: its lines joined by a space, so a reason that goes on after a colon, as
/// a list of cards does, still says it.
pub(crate) fn one_line(reason: &str) -> String {
    reason.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join(" ")
}

/// A time on the clock of this Mac, split into the parts a row's date is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LocalTime {
    pub year: i32,
    /// 1 for January to 12 for December.
    pub month: u32,
    pub day: u32,
    /// 0 for Sunday to 6 for Saturday.
    pub weekday: u32,
    pub hour: u32,
    pub minute: u32,
}

/// The local time of a Unix time, in this Mac's time zone.
pub(crate) fn local_time(unix: u64) -> LocalTime {
    let at = libc::time_t::try_from(unix).unwrap_or(libc::time_t::MAX);
    // SAFETY: `tm` is plain numbers (and a pointer `localtime_r` sets or leaves null), so a zeroed
    // one is a valid value; `localtime_r` only writes through the two pointers given, which live
    // through the call.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let done = unsafe { libc::localtime_r(&at, &mut tm) };
    if done.is_null() {
        return LocalTime { year: 1970, month: 1, day: 1, weekday: 4, hour: 0, minute: 0 };
    }
    let part = |n: libc::c_int| u32::try_from(n).unwrap_or(0);
    LocalTime {
        year: tm.tm_year + 1900,
        month: part(tm.tm_mon) + 1,
        day: part(tm.tm_mday),
        weekday: part(tm.tm_wday),
        hour: part(tm.tm_hour),
        minute: part(tm.tm_min),
    }
}

/// "Sun 6 Dec 2026, 05:37".
pub(crate) fn date_words(t: &LocalTime) -> String {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!(
        "{} {} {} {}, {:02}:{:02}",
        DAYS[t.weekday as usize % 7],
        t.day,
        MONTHS[(t.month as usize + 11) % 12],
        t.year,
        t.hour,
        t.minute
    )
}

/// The table: one track for each column, each as wide as its widest cell.
fn table() -> Node {
    Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::auto(COLUMNS),
        column_gap: px(24),
        row_gap: px(10),
        align_items: AlignItems::Center,
        justify_items: JustifyItems::Start,
        justify_content: JustifyContent::Start,
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_words_reads_plainly() {
        let t = LocalTime { year: 2026, month: 12, day: 6, weekday: 0, hour: 5, minute: 7 };
        assert_eq!(date_words(&t), "Sun 6 Dec 2026, 05:07");
        let t = LocalTime { year: 2027, month: 1, day: 31, weekday: 6, hour: 23, minute: 59 };
        assert_eq!(date_words(&t), "Sat 31 Jan 2027, 23:59");
    }

    #[test]
    fn local_time_is_the_clocks_time() {
        // 1970-01-02 12:00 UTC is, in a zone from UTC-12 to UTC+14, the 2nd of January 1970 or,
        // east of UTC+12, the 3rd.
        let t = local_time(86_400 + 12 * 3600);
        assert_eq!((t.year, t.month), (1970, 1));
        assert!((2..=3).contains(&t.day), "{}", t.day);
        assert!(t.weekday < 7 && t.hour < 24 && t.minute < 60);
        // 2026-12-06 12:00 UTC is the 6th, a Sunday, in a zone from UTC-12 to UTC+11, and the 7th,
        // a Monday, east of that.
        let t = local_time(1_796_558_400);
        assert_eq!((t.year, t.month), (2026, 12));
        assert!([(6, 0), (7, 1)].contains(&(t.day, t.weekday)), "{} {}", t.day, t.weekday);
    }

    #[test]
    fn a_reason_keeps_all_its_lines() {
        let reason = "the decks have cards the engine can't play:\nOP01-001 Foo\n\nOP02-002 Bar";
        assert_eq!(one_line(reason), "the decks have cards the engine can't play: OP01-001 Foo OP02-002 Bar");
        assert_eq!(one_line("one line"), "one line");
    }

    #[test]
    fn only_new_or_changed_files_are_read_again() {
        let library = Library::load(&optcg_cards::repo_path("")).expect("the repo's card data");
        let dir = std::env::temp_dir().join(format!("optcg-app-past-cache-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp folder");
        std::fs::write(dir.join("a.json"), "not json").expect("written");
        std::fs::write(dir.join("b.json"), "not json either").expect("written");
        let mut cache = PastCache::default();
        assert_eq!(refresh(&mut cache, &dir, &library).1, 2, "the first visit reads both");
        assert_eq!(refresh(&mut cache, &dir, &library).1, 0, "the next reads none");
        std::fs::write(dir.join("a.json"), "still not json").expect("written");
        std::fs::write(dir.join("c.json"), "{}").expect("written");
        let (games, read) = refresh(&mut cache, &dir, &library);
        assert_eq!((games.len(), read), (3, 2), "the changed file and the new one");
        std::fs::remove_file(dir.join("c.json")).expect("removed");
        assert_eq!(refresh(&mut cache, &dir, &library).0.len(), 2, "a removed file is gone");
        std::fs::remove_dir_all(&dir).expect("temp folder goes");
    }
}
