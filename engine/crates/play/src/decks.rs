//! The deck list: each `*.txt` in the decks folder, offered, or refused with a plain reason.

use std::collections::BTreeSet;
use std::fmt;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use optcg_cards::{CardDb, CardKind, DeckError, DeckFormat, DeckList, Unsupported, check_deck, parse_deck, problems};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckFile {
    pub name: String,
    pub text: String,
}

/// Where a deck file lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// `decks/mine/`: decks built on the board.
    Mine,
    /// `decks/`: the training decks, which nothing here writes.
    Training,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeckChoice {
    pub file: DeckFile,
    pub origin: Origin,
    pub list: DeckList,
    /// Why the engine won't play this deck. `None` means it can.
    pub refusal: Option<String>,
}

/// Why a deck can't start a game.
pub(crate) enum Refusal {
    /// The text isn't a deck.
    Unreadable(DeckError),
    /// Some of its cards aren't playable yet. `distinct` counts its different card ids, leader
    /// included.
    Cards {
        refused: Unsupported,
        distinct: usize,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Unreadable(error) => write!(f, "{error}"),
            Refusal::Cards { refused, distinct } => write!(
                f,
                "{} of {distinct} different cards can't be played yet",
                refused.cards.len()
            ),
        }
    }
}

/// The deck a file holds, by the one reader, with its Leader first. A line the reader couldn't
/// read refuses the file and names the line.
pub(crate) fn read_deck(text: &str, db: &CardDb) -> Result<DeckList, DeckError> {
    let (list, unread) = DeckList::read_numbered(text);
    match unread.into_iter().next() {
        Some((line, text)) => Err(DeckError::BadLine { line, text }),
        None => Ok(list.with_leader_first(db)),
    }
}

/// Runs the engine's own playability check on a list. The text of a game is what comes back: the
/// list's `copy_text`, which is what the engine reads.
pub(crate) fn vet_list(list: &DeckList, db: &CardDb) -> Result<String, Refusal> {
    let text = list.copy_text();
    let deck = parse_deck(&text, db).map_err(Refusal::Unreadable)?;
    check_deck(&deck, db).map_err(|refused| {
        let distinct = std::iter::once(deck.leader)
            .chain(deck.cards.iter().copied())
            .collect::<BTreeSet<_>>()
            .len();
        Refusal::Cards { refused, distinct }
    })?;
    Ok(text)
}

/// Reads the deck file and runs the playability check on it. The text of a game is what comes back.
pub(crate) fn vet(text: &str, db: &CardDb) -> Result<String, Refusal> {
    vet_list(&read_deck(text, db).map_err(Refusal::Unreadable)?, db)
}

/// The one line that says why a deck of mine can't be played, or `None` when it can: its first
/// problem with the rules, or else the cards the engine can't play yet.
fn refusal_of_mine(list: &DeckList, unread: &[(usize, String)], db: &CardDb) -> Option<String> {
    let mut found: Vec<String> = unread.iter().map(|(_, line)| format!("Can't read the line {line:?}")).collect();
    found.extend(problems(list, db));
    match found.split_first() {
        Some((first, [])) => Some(first.clone()),
        Some((first, rest)) => Some(format!("{first} and {} more", rest.len())),
        None => vet_list(list, db).err().map(|r| r.to_string()),
    }
}

fn stem(path: &Path) -> String {
    path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

fn deck_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")))
        .collect();
    paths.sort_by_key(|p| stem(p));
    paths
}

/// Where each line of `text` is, without its end. A line ends at CRLF, CR or LF, as the reader
/// reads them (`DeckList::read_numbered`), so a line number means the same everywhere here.
fn line_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let bytes = text.as_bytes();
    let (mut lines, mut start, mut i) = (Vec::new(), 0, 0);
    while i < bytes.len() {
        if matches!(bytes[i], b'\r' | b'\n') {
            lines.push(start..i);
            if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    if start < text.len() {
        lines.push(start..text.len());
    }
    lines
}

/// A file's text without a byte order mark, and the lines that aren't text: a line with a byte
/// that isn't UTF-8 is a single space in the text (so the lines stay where they are) and comes
/// back with its number, as written with `?` for the bad bytes.
fn decode(bytes: &[u8]) -> (String, Vec<(usize, String)>) {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return (text.trim_start_matches('\u{feff}').to_owned(), Vec::new());
    }
    let lossy = String::from_utf8_lossy(bytes);
    let text = lossy.trim_start_matches('\u{feff}');
    let (mut kept, mut bad, mut at) = (String::new(), Vec::new(), 0);
    for (n, line) in line_ranges(text).into_iter().enumerate() {
        kept.push_str(&text[at..line.start]);
        if text[line.clone()].contains('\u{fffd}') {
            bad.push((n + 1, text[line.clone()].trim().replace('\u{fffd}', "?")));
            kept.push(' ');
        } else {
            kept.push_str(&text[line.clone()]);
        }
        at = line.end;
    }
    kept.push_str(&text[at..]);
    (kept, bad)
}

/// What a line of a deck file is to the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Blank,
    Card,
    /// A line the app writes itself: the format, no Leader yet.
    Own,
    /// A line the reader skips, kept as it was written: a `/` or `//` line, a DON!! line.
    Note(String),
    /// A line the reader couldn't read, as it was written (trimmed).
    Unread(String),
}

/// Every line of a file, told apart by the one rule. Nothing falls between a card, a note and a
/// line not read: whatever the reader doesn't take as a card, the format or "No Leader yet" and
/// doesn't skip is not read, and whatever it skips on purpose is a note.
pub fn lines_of_file(bytes: &[u8]) -> Vec<Line> {
    let (text, bad) = decode(bytes);
    let (_, unread) = DeckList::read_numbered(&text);
    let own = |slashes: &str| {
        let word = slashes.trim_start_matches('/').trim();
        [UNLIMITED, "standard", NO_LEADER].iter().any(|w| word.eq_ignore_ascii_case(w))
    };
    line_ranges(&text)
        .into_iter()
        .enumerate()
        .map(|(n, range)| {
            let line = text[range].trim();
            if let Some((_, shown)) = bad.iter().find(|(at, _)| *at == n + 1) {
                return Line::Unread(shown.clone());
            }
            if unread.iter().any(|(at, _)| *at == n + 1) {
                return Line::Unread(line.to_owned());
            }
            if line.is_empty() {
                return Line::Blank;
            }
            let (alone, _) = DeckList::read_numbered(line);
            if alone.leader.is_some() || !alone.cards.is_empty() {
                Line::Card
            } else if line.starts_with('/') && own(line) {
                Line::Own
            } else {
                Line::Note(line.to_owned())
            }
        })
        .collect()
}

/// The list a text holds, with its Leader in the Leader's place, and the lines it couldn't read.
/// Only a card that is a Leader stands in the Leader's place: a list without one stays without one.
/// An id the card list doesn't know may stay there, to be shown by its number and replaced.
pub fn read_list(text: &str, db: &CardDb) -> (DeckList, Vec<(usize, String)>) {
    let (list, unread) = DeckList::read_numbered(text);
    if comment_lines(text).any(|c| c.eq_ignore_ascii_case(NO_LEADER)) {
        return (only_a_leader_leads(list, db), unread);
    }
    (only_a_leader_leads(list.with_leader_first(db), db), unread)
}

const NO_LEADER: &str = "no leader yet";
const UNLIMITED: &str = "unlimited";

/// The words of each comment line of a text, without the slashes.
fn comment_lines(text: &str) -> impl Iterator<Item = &str> {
    line_ranges(text).into_iter().filter_map(move |r| text[r].trim().strip_prefix('/').map(|c| c.trim_start_matches('/').trim()))
}

fn only_a_leader_leads(mut list: DeckList, db: &CardDb) -> DeckList {
    let no_leader = list.leader.as_deref().and_then(|id| db.idx(id)).is_some_and(|i| db.def(i).kind != CardKind::Leader);
    if no_leader && let Some(id) = list.leader.take() {
        match list.cards.iter_mut().find(|(known, _)| *known == id) {
            Some(entry) => entry.1 = entry.1.saturating_add(1),
            None => list.cards.insert(0, (id, 1)),
        }
    }
    list
}

/// `read_list` of a file's bytes. A line with a byte that isn't UTF-8 is a line not read.
pub fn read_bytes(bytes: &[u8], db: &CardDb) -> (DeckList, Vec<(usize, String)>) {
    let (text, mut unread) = decode(bytes);
    let (list, rest) = read_list(&text, db);
    unread.extend(rest);
    unread.sort_by_key(|(line, _)| *line);
    (list, unread)
}

/// What Copy list puts on the clipboard: the sim's lines, under a comment line the sim skips when
/// the format isn't Standard, and one that says there is no Leader yet, so the first card isn't
/// read back as the Leader.
pub fn list_text(list: &DeckList) -> String {
    deck_text(list, &[])
}

/// What a deck file holds: its notes (the `//` lines a person wrote, in their order), then what
/// `list_text` holds.
pub fn deck_text(list: &DeckList, notes: &[String]) -> String {
    let mut out: String = notes.iter().map(|note| format!("{note}\n")).collect();
    if list.format == DeckFormat::Unlimited {
        out += "// Unlimited\n";
    }
    if list.leader.is_none() && list.cards.iter().any(|(_, n)| *n > 0) {
        out += "// No Leader yet\n";
    }
    out + &list.copy_text()
}

/// The notes of a deck file, as written and in their order: its `/` and `//` lines and its DON!!
/// lines, which the reader skips, apart from the ones the app writes itself.
pub fn notes_of(bytes: &[u8]) -> Vec<String> {
    lines_of_file(bytes).into_iter().filter_map(|line| if let Line::Note(note) = line { Some(note) } else { None }).collect()
}

/// A deck file as listed: what `DeckChoice` says, the bytes the file holds now, and the lines of
/// it that weren't read.
#[derive(Clone, Debug)]
pub struct Listed {
    pub choice: DeckChoice,
    pub bytes: Vec<u8>,
    pub unread: Vec<(usize, String)>,
}

fn listed(path: &Path, origin: Origin, db: &CardDb) -> Listed {
    let name = stem(path);
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            return Listed {
                choice: DeckChoice {
                    file: DeckFile { name, text: String::new() },
                    origin,
                    list: DeckList::default(),
                    refusal: Some(DeckError::Io(format!("{}: {e}", path.display())).to_string()),
                },
                bytes: Vec::new(),
                unread: Vec::new(),
            };
        }
    };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let (mut list, unread) = read_bytes(&bytes, db);
    let refusal = match origin {
        Origin::Mine => refusal_of_mine(&list, &unread, db),
        Origin::Training => {
            list.format = DeckFormat::Unlimited;
            match unread.first() {
                Some((line, text)) => Some(DeckError::BadLine { line: *line, text: text.clone() }.to_string()),
                None => vet_list(&list, db).err().map(|r| r.to_string()),
            }
        }
    };
    Listed { choice: DeckChoice { file: DeckFile { name, text }, origin, list, refusal }, bytes, unread }
}

/// Every deck of mine (`mine/` in `decks_dir`), then every training deck (`*.txt` in `decks_dir`),
/// each sorted by name, with the bytes each file holds. A missing folder has no decks.
pub fn listed_decks(decks_dir: &Path, db: &CardDb) -> Vec<Listed> {
    deck_files(&decks_dir.join(MINE))
        .iter()
        .map(|path| listed(path, Origin::Mine, db))
        .chain(deck_files(decks_dir).iter().map(|path| listed(path, Origin::Training, db)))
        .collect()
}

/// `listed_decks` without the bytes. A training deck is judged only on whether its cards can be
/// played.
pub fn deck_choices(decks_dir: &Path, db: &CardDb) -> Vec<DeckChoice> {
    listed_decks(decks_dir, db).into_iter().map(|l| l.choice).collect()
}

/// The training decks' file names and the names the pages show for them.
const READABLE: [(&str, &str); 4] = [("rocks", "Rocks"), ("buggy_user", "Buggy"), ("luffy_rg", "Luffy"), ("robin_gy", "Robin")];

/// The name the pages show for a training deck's file name: its readable name, else the file's.
pub fn readable_name(file_name: &str) -> String {
    READABLE.iter().find(|(file, _)| *file == file_name).map_or_else(|| file_name.to_owned(), |(_, shown)| (*shown).to_owned())
}

/// The start of the files that say a training deck was copied: `.prebuilt-<its file name>`.
const PREBUILT_MARK: &str = ".prebuilt-";

/// `name copy`, or `name copy 2` and on: the first name no deck of mine or training deck has.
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

/// What a mark file `decks/mine/.prebuilt-<file name>` says of one training deck's copy.
enum Copying {
    /// The copy is on disk, or was made and may have been deleted since: never make it again.
    Done,
    /// The copy was begun under this name: it is there, or it is made again under the same name.
    Making(String),
}

fn read_copying(path: &Path) -> std::io::Result<Option<Copying>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(match text.trim() {
            "done" => Some(Copying::Done),
            other => other.strip_prefix("making ").map(|name| Copying::Making(name.to_owned())),
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// A path in `dir` that no other writer, of this process or another, uses.
fn own_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    static MADE: AtomicU64 = AtomicU64::new(0);
    dir.join(format!("{PREBUILT_MARK}{stem}.{}-{}.{ext}", std::process::id(), MADE.fetch_add(1, Ordering::Relaxed)))
}

/// Writes `text` to a file of its own, then links it to `to` only if `to` isn't there: `Ok(false)`
/// when it is. Whoever gets there first wins, and nobody overwrites.
fn put_new(dir: &Path, stem: &str, ext: &str, text: &str, to: &Path) -> std::io::Result<bool> {
    let temp = own_path(dir, stem, ext);
    std::fs::write(&temp, text)?;
    let linked = std::fs::hard_link(&temp, to);
    let _ = std::fs::remove_file(&temp);
    match linked {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

/// Replaces the mark with `text`, whole or not at all.
fn set_mark(dir: &Path, stem: &str, mark: &Path, text: &str) -> std::io::Result<()> {
    let temp = own_path(dir, stem, "mark");
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, mark).inspect_err(|_| {
        let _ = std::fs::remove_file(&temp);
    })
}

/// Puts a copy of each training deck in `decks/mine/` as the person's own, once: under its shown
/// name (Rocks, Buggy, Luffy, Robin), or, where a deck of mine or a training deck already has that
/// name, under a free one as the deck builder names a copy. It never overwrites a file and never
/// writes in `decks/`. Returns the names of the copies made.
///
/// Each training deck has a mark in `decks/mine/` that moves through states, so that a start that
/// is killed at any point loses no copy, and a copy that is deleted never comes back. The copy is
/// written to a file of its own first. Then the mark says `making <name>`, which is made whole or
/// not at all, and the first of two starts at one moment to make it names the copy. Then the copy
/// is linked into place, which fails if the name is taken, and last the mark says `done`. A start
/// that finds `making <name>` with the copy there marks it done; without it, it makes the copy
/// under that name. A training deck that can't be read is named in one line at the end, and the
/// others are copied; a folder that can't be written fails before anything is made.
pub fn seed_prebuilt(root: &Path) -> std::io::Result<Vec<String>> {
    let decks = root.join("decks");
    let mine = decks.join(MINE);
    let other = |why: String| std::io::Error::other(why);
    plain_folder(&mine, "decks/mine").map_err(other)?;
    std::fs::create_dir_all(&mine)?;
    let (mut made, mut unread) = (Vec::new(), Vec::new());
    for path in deck_files(&decks) {
        let id = stem(&path);
        let mark = mine.join(format!("{PREBUILT_MARK}{id}"));
        for _ in 0..4 {
            let state = match read_copying(&mark) {
                Ok(state) => state,
                Err(e) => {
                    unread.push(format!("The copy of {id} wasn't made: {e}"));
                    break;
                }
            };
            let text = match &state {
                Some(Copying::Done) => break,
                Some(Copying::Making(name)) if mine.join(format!("{name}.txt")).is_file() => {
                    set_mark(&mine, &id, &mark, "done")?;
                    break;
                }
                _ => match std::fs::read_to_string(&path) {
                    Ok(text) => deck_text(&DeckList::read(&text).0, &[]),
                    Err(e) => {
                        unread.push(format!("The copy of {id} wasn't made: {e}"));
                        break;
                    }
                },
            };
            let name = match state {
                Some(Copying::Making(name)) => name,
                _ => {
                    let taken = |n: &str| deck_files(&mine).iter().chain(&deck_files(&decks)).any(|p| same_name(&stem(p), n));
                    let shown = readable_name(&id);
                    let name = if taken(&shown) { free_copy_name(&shown, taken) } else { shown };
                    // The first start to write the mark names the copy; another adopts its name.
                    if !put_new(&mine, &id, "mark", &format!("making {name}"), &mark)? {
                        continue;
                    }
                    name
                }
            };
            if put_new(&mine, &id, "copy", &text, &mine.join(format!("{name}.txt")))? {
                made.push(name);
            }
            set_mark(&mine, &id, &mark, "done")?;
            break;
        }
    }
    if unread.is_empty() { Ok(made) } else { Err(other(unread.join(" "))) }
}

const MINE: &str = "mine";
const DELETED: &str = "deleted";
const UNSAVED: &str = ".unsaved";
const MAX_NAME: usize = 40;

#[derive(Debug)]
pub enum SaveDeckError {
    /// The name can't be a file's name, in words for the person who typed it.
    BadName(String),
    /// A deck of mine already has the name, and the caller didn't say to replace it.
    Exists,
    /// The name is a training deck's.
    TrainingName(String),
    /// The file isn't what this deck was read from or last saved as, or it is gone: someone changed
    /// it outside the app.
    ChangedOutside(String),
    /// The same, and the name asked for is another deck of mine: one yes would replace both.
    ChangedOutsideAndTaken { file: String, taken: String },
    Io(String),
}

impl fmt::Display for SaveDeckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveDeckError::BadName(reason) => write!(f, "{reason}"),
            SaveDeckError::Exists => write!(f, "A deck with that name is already saved."),
            SaveDeckError::TrainingName(name) => write!(f, "{name} is the name of a training deck. Pick another name."),
            SaveDeckError::ChangedOutside(name) => {
                write!(f, "{name} was changed outside this app. Replace it, or save yours as a copy?")
            }
            SaveDeckError::ChangedOutsideAndTaken { file, taken } => {
                write!(f, "{file} was changed outside this app, and a deck named {taken} is already saved.")
            }
            SaveDeckError::Io(e) => write!(f, "The deck wasn't saved: {e}"),
        }
    }
}

impl std::error::Error for SaveDeckError {}

/// A character a deck's name may hold: a letter or digit (with the marks that make an accent of
/// its own), a space, `-`, `_` or `'`.
fn name_char(c: char) -> bool {
    c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(&c) || matches!(c, ' ' | '-' | '_' | '\'')
}

/// A name may hold letters, digits, spaces, `-`, `_` and `'`, up to 40 characters, and doesn't
/// start or end with a space. So it can't hold a slash, a dot or a control character.
fn check_name(name: &str) -> Result<(), SaveDeckError> {
    let bad = |reason: &str| Err(SaveDeckError::BadName(reason.to_owned()));
    if name.trim().is_empty() {
        return bad("Give the deck a name.");
    }
    if name != name.trim_matches(' ') {
        return bad("A name can't start or end with a space.");
    }
    if name.chars().count() > MAX_NAME || !name.chars().all(name_char) {
        return bad("A name can hold letters, digits, spaces, - _ and ' (up to 40 characters).");
    }
    Ok(())
}

/// The nearest name a deck may have to `name`, and one line on what was wrong with it. `None` when
/// the name is fine.
pub fn nearest_name(name: &str) -> Option<(String, String)> {
    check_name(name).err()?;
    let mut bad: Vec<char> = Vec::new();
    for c in name.chars().filter(|c| !name_char(*c)) {
        if !bad.contains(&c) {
            bad.push(c);
        }
    }
    let mut nearest: String = name.chars().filter(|c| name_char(*c)).collect::<String>().trim_matches(' ').to_owned();
    if nearest.chars().count() > MAX_NAME {
        nearest = nearest.chars().take(MAX_NAME).collect::<String>().trim_end().to_owned();
    }
    if nearest.is_empty() {
        nearest = "Deck".to_owned();
    }
    let shown: Vec<String> =
        bad.iter().map(|c| if c.is_control() { "a control character".to_owned() } else { format!("\"{c}\"") }).collect();
    let line = if !shown.is_empty() {
        format!("A deck name can't hold {}, so the box now says {nearest}. Click Save to use it.", shown.join(" and "))
    } else if name.trim().is_empty() {
        format!("A deck needs a name, so the box now says {nearest}. Click Save to use it.")
    } else if name != name.trim_matches(' ') {
        format!("A name can't start or end with a space, so the box now says {nearest}. Click Save to use it.")
    } else {
        format!("A name can hold up to {MAX_NAME} characters, so the box now says {nearest}. Click Save to use it.")
    };
    Some((nearest, line))
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Where a folder stands: not there, or a real folder. A link, or a file, is an error in words.
fn plain_folder(path: &Path, shown: &str) -> Result<bool, String> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(format!("{shown} is a link, not a folder. Nothing was changed.")),
        Ok(meta) if meta.is_dir() => Ok(true),
        Ok(_) => Err(format!("{shown} is not a folder. Nothing was changed.")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("{shown} can't be looked at: {e}. Nothing was changed.")),
    }
}

/// `path` as a real folder, made when it is missing.
fn ensure_plain_folder(path: &Path, shown: &str) -> Result<(), String> {
    if !plain_folder(path, shown)? {
        std::fs::create_dir_all(path).map_err(|e| format!("{shown} can't be made: {e}"))?;
        if !plain_folder(path, shown)? {
            return Err(format!("{shown} can't be made."));
        }
    }
    Ok(())
}

fn is_training_name(decks: &Path, name: &str) -> bool {
    deck_files(decks).iter().any(|p| same_name(&stem(p), name))
}

static SAVES: AtomicU64 = AtomicU64::new(0);

/// A name for a temporary file that no other save uses: not another save of this process, and not
/// a file left by an earlier process with the same number.
fn temp_path(mine: &Path, name: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let save = SAVES.fetch_add(1, Ordering::Relaxed);
    mine.join(format!(".{name}.{}-{save}-{nanos}.tmp", std::process::id()))
}

/// The file `placed` as `decks/mine` really lists it, however the disk folded its name (case,
/// accents, `ß` and `ss`).
#[cfg(unix)]
fn listed_as(mine: &Path, placed: &Path) -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt as _;
    let wanted = std::fs::symlink_metadata(placed).ok()?;
    deck_files(mine).into_iter().find(|p| {
        std::fs::symlink_metadata(p).is_ok_and(|m| m.dev() == wanted.dev() && m.ino() == wanted.ino())
    })
}

#[cfg(not(unix))]
fn listed_as(_mine: &Path, _placed: &Path) -> Option<PathBuf> {
    None
}

/// Gives the file just written into `placed` the spelling of `target`, whatever the letters.
/// Returns where the file is.
fn respell(mine: &Path, placed: &Path, target: &Path) -> PathBuf {
    let listed = listed_as(mine, placed).unwrap_or_else(|| placed.to_path_buf());
    if listed.file_name() == target.file_name() {
        return listed;
    }
    std::fs::rename(&listed, target).map_or(listed, |()| target.to_path_buf())
}

/// What the app last read from a deck's file or wrote into it: the file's name (as listed), its
/// bytes, and whether every line of it was read. A save takes this along, so it can tell a file it
/// may replace from one that someone else changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub name: String,
    pub bytes: Vec<u8>,
    /// False when lines of the file weren't read: the original is kept before a save replaces it.
    pub complete: bool,
}

/// How a save goes about it.
#[derive(Clone, Copy, Debug, Default)]
pub struct How {
    /// The person said yes to replacing the file that is there (and the file is kept first).
    pub replace: bool,
    /// A copy: the deck it was read from stays where it is.
    pub copy: bool,
}

/// What a save did.
#[derive(Clone, Debug)]
pub struct Saved {
    pub path: PathBuf,
    /// The file's name as listed.
    pub name: String,
    /// What the file holds now.
    pub bytes: Vec<u8>,
    /// The files kept in `decks/mine/deleted/` before they were replaced.
    pub kept: Vec<PathBuf>,
    /// The deck this one was renamed from, moved to `decks/mine/deleted/`.
    pub moved_aside: Option<String>,
    /// Where it went.
    pub aside_to: Option<PathBuf>,
    /// Why that move failed: the deck is still in `decks/mine`.
    pub aside_error: Option<String>,
}

#[cfg(unix)]
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    match (std::fs::symlink_metadata(a), std::fs::symlink_metadata(b)) {
        (Ok(x), Ok(y)) => x.dev() == y.dev() && x.ino() == y.ino(),
        _ => false,
    }
}

#[cfg(not(unix))]
fn same_file(a: &Path, b: &Path) -> bool {
    a == b
}

/// Copies `bytes` into `deleted` under a free name made of `name`.
fn keep_bytes(deleted: &Path, name: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let path = claim_free_name(deleted, name)?;
    let written = std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()));
    match written {
        Ok(()) => Ok(path),
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            Err(e)
        }
    }
}

/// Saves a deck of mine as `decks/mine/<name>.txt` under `root`, through a temporary file renamed
/// into place, so no reader sees half a file. `held` is what the app last read from this deck's
/// file or wrote into it, `None` for a deck that was never on disk.
///
/// No deck is lost, whatever the screen does. The file this replaces is first copied to
/// `decks/mine/deleted/`, unless its bytes are the ones `held` says, and then only when every line
/// of it was read. When the deck's own file isn't what `held` says, or is gone, nothing is written
/// and the answer is `ChangedOutside` (unless `how.replace`). A name that is another deck of mine
/// is `Exists` unless `how.replace`. A rename moves the old file to `deleted/` after the new one is
/// there, and tells the two files apart by device and inode, not by name. When the old file can't be
/// kept, nothing is written. Nothing else is written: not a training deck, not another folder, and
/// nothing at all when `decks/mine` or `decks/mine/deleted` is a link.
pub fn save_deck_from(
    root: &Path,
    name: &str,
    list: &DeckList,
    notes: &[String],
    held: Option<&Held>,
    how: How,
) -> Result<Saved, SaveDeckError> {
    save_attempt(root, name, list, notes, held, how, 5)
}

/// One go at a save. A file made by someone else between the look and the write is looked at again
/// when the person said to replace, so it is kept like any other.
fn save_attempt(
    root: &Path,
    name: &str,
    list: &DeckList,
    notes: &[String],
    held: Option<&Held>,
    how: How,
    tries: u32,
) -> Result<Saved, SaveDeckError> {
    check_name(name)?;
    let decks = root.join("decks");
    let mine = decks.join(MINE);
    let deleted = mine.join(DELETED);
    let io = |e: std::io::Error| SaveDeckError::Io(e.to_string());
    plain_folder(&mine, "decks/mine").map_err(SaveDeckError::Io)?;
    plain_folder(&deleted, "decks/mine/deleted").map_err(SaveDeckError::Io)?;
    if is_training_name(&decks, name) {
        return Err(SaveDeckError::TrainingName(name.to_owned()));
    }
    let files = deck_files(&mine);
    let target = mine.join(format!("{name}.txt"));
    let in_list = |wanted: &Path| -> Option<PathBuf> {
        files
            .iter()
            .find(|p| p.file_name() == wanted.file_name())
            .or_else(|| files.iter().find(|p| same_file(p, wanted)))
            .cloned()
    };
    let existing = in_list(&target).or_else(|| files.iter().find(|p| same_name(&stem(p), name)).cloned());
    let held_path = held.and_then(|h| in_list(&mine.join(format!("{}.txt", h.name))));
    let is_self = !how.copy
        && held.is_some_and(|h| {
            same_name(&h.name, name) || matches!((&held_path, &existing), (Some(a), Some(b)) if same_file(a, b))
        });
    let current = existing.as_ref().and_then(|p| std::fs::read(p).ok());
    if let (false, false, false, Some(h), Some(old)) = (how.copy, how.replace, is_self, held, &held_path)
        && std::fs::read(old).is_ok_and(|now| now != h.bytes)
    {
        return Err(match &existing {
            Some(taken) => SaveDeckError::ChangedOutsideAndTaken { file: h.name.clone(), taken: stem(taken) },
            None => SaveDeckError::ChangedOutside(h.name.clone()),
        });
    }
    let mut keep = false;
    if let (true, Some(h)) = (is_self, held) {
        match (&existing, &current) {
            (None, _) if !how.replace => return Err(SaveDeckError::ChangedOutside(name.to_owned())),
            (None, _) => {}
            (Some(_), Some(now)) if *now == h.bytes => keep = !h.complete,
            (Some(_), _) if !how.replace => return Err(SaveDeckError::ChangedOutside(name.to_owned())),
            (Some(_), _) => keep = true,
        }
    } else if existing.is_some() {
        if !how.replace {
            return Err(SaveDeckError::Exists);
        }
        keep = true;
    }
    let mut kept = Vec::new();
    if let (true, Some(old)) = (keep, &existing) {
        let keep_it = |old: &Path| -> std::io::Result<PathBuf> {
            ensure_plain_folder(&deleted, "decks/mine/deleted").map_err(std::io::Error::other)?;
            match &current {
                Some(bytes) => keep_bytes(&deleted, &stem(old), bytes),
                None => {
                    let claimed = claim_free_name(&deleted, &stem(old))?;
                    std::fs::rename(old, &claimed).map(|()| claimed.clone()).inspect_err(|_| {
                        let _ = std::fs::remove_file(&claimed);
                    })
                }
            }
        };
        match keep_it(old) {
            Ok(path) => kept.push(path),
            Err(e) => {
                return Err(SaveDeckError::Io(format!("the old file can't be kept in decks/mine/deleted: {e}. Nothing was saved")));
            }
        }
    }
    ensure_plain_folder(&mine, "decks/mine").map_err(SaveDeckError::Io)?;
    let bytes = deck_text(list, notes).into_bytes();
    let temp = temp_path(&mine, name);
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .and_then(|mut file| file.write_all(&bytes).and_then(|()| file.sync_all()));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&temp);
        return Err(io(e));
    }
    let path = match &existing {
        Some(into) => {
            if let Err(e) = std::fs::rename(&temp, into) {
                let _ = std::fs::remove_file(&temp);
                return Err(io(e));
            }
            respell(&mine, into, &target)
        }
        None => {
            let placed = std::fs::hard_link(&temp, &target);
            let _ = std::fs::remove_file(&temp);
            match placed {
                Ok(()) => target.clone(),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    return if how.replace && tries > 0 {
                        save_attempt(root, name, list, notes, held, how, tries - 1)
                    } else {
                        Err(SaveDeckError::Exists)
                    };
                }
                Err(e) => return Err(io(e)),
            }
        }
    };
    let (mut moved_aside, mut aside_to, mut aside_error) = (None, None, None);
    if let (false, false, Some(h), Some(old)) = (how.copy, is_self, held, &held_path)
        && std::fs::symlink_metadata(old).is_ok()
        && !same_file(old, &path)
    {
        let moved = ensure_plain_folder(&deleted, "decks/mine/deleted")
            .map_err(std::io::Error::other)
            .and_then(|()| claim_free_name(&deleted, &h.name))
            .and_then(|claimed| std::fs::rename(old, &claimed).map(|()| claimed.clone()).inspect_err(|_| {
                let _ = std::fs::remove_file(&claimed);
            }));
        match moved {
            Ok(to) => (moved_aside, aside_to) = (Some(h.name.clone()), Some(to)),
            Err(e) => aside_error = Some(e.to_string()),
        }
    }
    Ok(Saved { name: stem(&path), path, bytes, kept, moved_aside, aside_to, aside_error })
}

/// `save_deck_from` for a caller that knows nothing of the file: it never says `ChangedOutside`, and
/// whatever it replaces is kept in `decks/mine/deleted/`.
pub fn save_deck(root: &Path, name: &str, list: &DeckList, replace: bool) -> Result<PathBuf, SaveDeckError> {
    save_deck_from(root, name, list, &[], None, How { replace, copy: false }).map(|saved| saved.path)
}

/// Takes a name in `deleted` by creating the file, which fails when the name is taken, so two
/// deletes at the same moment never share one.
fn claim_free_name(deleted: &Path, name: &str) -> std::io::Result<PathBuf> {
    let mut n = 1u64;
    loop {
        let path = deleted.join(if n == 1 { format!("{name}.txt") } else { format!("{name}-{n}.txt") });
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Moves a deck of mine to `decks/mine/deleted/`, under a free name, so a wrong click loses
/// nothing. A training deck isn't one of mine: only a file in `decks/mine` moves. When `decks/mine`
/// or `decks/mine/deleted` is a link, nothing moves.
pub fn delete_deck(root: &Path, name: &str) -> std::io::Result<()> {
    delete_deck_keeping(root, name, None).map(|_| ())
}

/// What a delete left in `decks/mine/deleted/`.
#[derive(Clone, Debug)]
pub struct Deleted {
    /// The deck's file, as it was.
    pub file: PathBuf,
    /// The unsaved changes, as `<name> (unsaved)`, when there were any.
    pub unsaved: Option<PathBuf>,
}

/// The names the files of a delete would get in `decks/mine/deleted/` now: the deck's file, and
/// its unsaved changes.
pub fn deleted_names(root: &Path, name: &str) -> (String, String) {
    let deleted = root.join("decks").join(MINE).join(DELETED);
    let free = |base: &str| {
        (1u64..)
            .map(|n| if n == 1 { format!("{base}.txt") } else { format!("{base}-{n}.txt") })
            .find(|candidate| std::fs::symlink_metadata(deleted.join(candidate)).is_err())
            .expect("a free name")
    };
    (free(name), free(&format!("{name} (unsaved)")))
}

/// `delete_deck`, and when the deck has `unsaved` changes they are kept too, in `deleted/` under
/// `<name> (unsaved)`, before anything moves. When either can't be kept, nothing is deleted. Any
/// deck listed under the decks of mine can be deleted, whatever its name or the case of `.txt`.
pub fn delete_deck_keeping(root: &Path, name: &str, unsaved: Option<&[u8]>) -> std::io::Result<Deleted> {
    use std::io::{Error, ErrorKind};
    if name.is_empty() || name.contains(['/', '\\', '\0']) || name == "." || name == ".." {
        return Err(Error::new(ErrorKind::InvalidInput, format!("{name:?} isn't the name of a deck")));
    }
    let mine = root.join("decks").join(MINE);
    let not_found = || Error::new(ErrorKind::NotFound, format!("no deck of mine is named {name}"));
    if !plain_folder(&mine, "decks/mine").map_err(Error::other)? {
        return Err(not_found());
    }
    let from = deck_files(&mine).into_iter().find(|p| stem(p) == name).ok_or_else(not_found)?;
    let deleted = mine.join(DELETED);
    ensure_plain_folder(&deleted, "decks/mine/deleted").map_err(Error::other)?;
    let kept = unsaved.map(|bytes| keep_bytes(&deleted, &format!("{name} (unsaved)"), bytes)).transpose()?;
    let moved = claim_free_name(&deleted, name).and_then(|claimed| {
        std::fs::rename(from, &claimed).map(|()| claimed.clone()).inspect_err(|_| {
            let _ = std::fs::remove_file(&claimed);
        })
    });
    match moved {
        Ok(file) => Ok(Deleted { file, unsaved: kept }),
        Err(e) => {
            if let Some(path) = kept {
                let _ = std::fs::remove_file(path);
            }
            Err(e)
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Unsaved work.
//
// Each run of the app that has a deck with unsaved changes keeps them in a file of its own in
// `decks/mine/.unsaved/`, named for the run (its process number and start time) and a counter. A
// run only ever writes and removes its own files. A run says it is still going by holding a lock
// on a file named for it, which the system lets go of however the run ends, so every file of a run
// that isn't going any more is offered, by every other run.

/// FNV-1a: a short mark of the bytes a deck was read from, kept in the unsaved file.
fn mark_of(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}

const HEADER: &str = "// Unsaved changes";

/// The open deck's unsaved changes as an unsaved file holds them: four comment lines, always the
/// same four, with the deck's name, the file it was opened from and what that held, and a blank
/// line; then the deck. A note of the deck can't be taken for a line of the header.
pub fn unsaved_bytes(name: &str, held: Option<&Held>, list: &DeckList, notes: &[String]) -> Vec<u8> {
    let one_line = |s: &str| s.replace(['\n', '\r'], " ");
    let (from, base) = held.map_or_else(|| (String::new(), String::new()), |h| (one_line(&h.name), format!("{:016x}", mark_of(&h.bytes))));
    format!("{HEADER}\n// name: {}\n// from: {from}\n// base: {base}\n\n{}", one_line(name), deck_text(list, notes)).into_bytes()
}

#[derive(Default)]
struct Header {
    name: Option<String>,
    from: Option<String>,
    base: Option<String>,
}

/// The header of an unsaved file and the rest of it. A file that doesn't start with all of the
/// header has none.
fn split_header(bytes: &[u8]) -> (Header, &[u8]) {
    let mut rest = bytes;
    let mut field = |key: &str| {
        let end = rest.iter().position(|b| *b == b'\n').map_or(rest.len(), |n| n + 1);
        let value = String::from_utf8_lossy(&rest[..end]).strip_prefix(key).map(|v| v.trim().to_owned());
        if value.is_some() {
            rest = &rest[end..];
        }
        value
    };
    let fields = (field(HEADER), field("// name: "), field("// from: "), field("// base: "), field(""));
    match fields {
        (Some(_), Some(name), Some(from), Some(base), Some(blank)) if blank.is_empty() => {
            let some = |v: String| (!v.is_empty()).then_some(v);
            (Header { name: some(name), from: some(from), base: some(base) }, rest)
        }
        _ => (Header::default(), bytes),
    }
}

/// Unsaved changes a run left on disk.
#[derive(Clone, Debug)]
pub struct Unsaved {
    /// Which file: its name in `decks/mine/.unsaved/`.
    pub id: String,
    pub name: String,
    /// The deck of mine it was opened from, and what that file held then, if it still does.
    pub from: Option<Held>,
    pub list: DeckList,
    /// The notes of the deck.
    pub notes: Vec<String>,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
    /// When the file was last written.
    pub at: SystemTime,
    /// The deck's file already holds all of it: there is nothing to offer.
    pub redundant: bool,
}

const LOCK_END: &str = ".lock";

fn read_one(mine: &Path, id: &str, path: &Path, db: &CardDb) -> Option<Unsaved> {
    let bytes = std::fs::read(path).ok()?;
    let at = std::fs::metadata(path).and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);
    let (Header { name, from, base }, body) = split_header(&bytes);
    let (list, _) = read_bytes(body, db);
    let notes = notes_of(body);
    let from = from.and_then(|from| {
        let now = std::fs::read(mine.join(format!("{from}.txt"))).ok()?;
        let wanted = u64::from_str_radix(base.as_deref()?, 16).ok()?;
        let complete = read_bytes(&now, db).1.is_empty();
        (mark_of(&now) == wanted).then_some(Held { name: from, bytes: now, complete })
    });
    let name = name.unwrap_or_else(|| "Deck".to_owned());
    let redundant = from.as_ref().is_some_and(|h| h.name == name && read_bytes(&h.bytes, db).0 == list && notes_of(&h.bytes) == notes);
    Some(Unsaved { id: id.to_owned(), name, from, list, notes, bytes, at, redundant })
}

/// The run an unsaved file belongs to: its name without the counter.
fn run_of(file: &str) -> &str {
    file.rsplit_once('-').map_or(file, |(run, _)| run)
}

/// Whether the run of this name is still going: it holds the lock on its file.
fn run_alive(dir: &Path, run: &str) -> bool {
    std::fs::File::open(dir.join(format!("{run}{LOCK_END}")))
        .is_ok_and(|file| matches!(file.try_lock_shared(), Err(std::fs::TryLockError::WouldBlock)))
}

/// The unsaved files of runs that aren't going any more: their names and where they are.
fn left_behind(dir: &Path) -> Vec<(String, PathBuf)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.path()))
        .filter(|(file, _)| !file.starts_with('.') && !file.ends_with(LOCK_END) && !run_alive(dir, run_of(file)))
        .collect()
}

fn left_unsaved(root: &Path, db: &CardDb) -> Vec<Unsaved> {
    let mine = root.join("decks").join(MINE);
    left_behind(&mine.join(UNSAVED)).into_iter().filter_map(|(id, path)| read_one(&mine, &id, &path, db)).collect()
}

/// Every unsaved file of a run that isn't going any more, newest first, apart from those that hold
/// nothing the deck's file doesn't. A run's own files, and those of every other run still going,
/// are not offered.
pub fn offered_unsaved(root: &Path, db: &CardDb) -> Vec<Unsaved> {
    let mut found: Vec<Unsaved> = left_unsaved(root, db).into_iter().filter(|u| !u.redundant).collect();
    found.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| b.id.cmp(&a.id)));
    found
}

/// Takes away the unsaved files of runs that ended and hold nothing that the deck's file doesn't.
pub fn tidy_unsaved(root: &Path, db: &CardDb) {
    let dir = root.join("decks").join(MINE).join(UNSAVED);
    for unsaved in left_unsaved(root, db).into_iter().filter(|u| u.redundant) {
        let _ = std::fs::remove_file(dir.join(&unsaved.id));
    }
}

/// The unsaved files of runs that ended which can't be read, each with why.
pub fn unreadable_unsaved(root: &Path) -> Vec<(String, String)> {
    let dir = root.join("decks").join(MINE).join(UNSAVED);
    let mut found: Vec<(String, String)> =
        left_behind(&dir).into_iter().filter_map(|(id, path)| std::fs::read(path).err().map(|e| (id, e.to_string()))).collect();
    found.sort();
    found
}

/// `decks/mine/.unsaved/`, made when it is missing.
fn unsaved_dir(mine: &Path) -> Result<PathBuf, String> {
    let dir = mine.join(UNSAVED);
    match std::fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() => Ok(dir),
        Ok(meta) if meta.file_type().is_symlink() => Err("decks/mine/.unsaved is a link, not a folder. Nothing was changed.".to_owned()),
        Ok(_) => Err("decks/mine/.unsaved is not a folder. Nothing was changed.".to_owned()),
        Err(_) => {
            std::fs::create_dir_all(&dir).map_err(|e| format!("decks/mine/.unsaved can't be made: {e}"))?;
            Ok(dir)
        }
    }
}

/// What `Run::check` found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    /// The folder, the lock and the deck's file are as the run left them.
    Fine,
    /// The deck's file is gone or has changed: write it again.
    Rewrite,
    /// The folder or the lock file is gone or another: start the run again.
    Rebuild,
}

/// One run's claim on `decks/mine/.unsaved/`. It holds the lock that says the run is going, for as
/// long as it lives. However the run ends, the lock goes, and what the run kept is offered.
#[derive(Debug)]
pub struct Run {
    dir: PathBuf,
    id: String,
    next: u64,
    lock: std::fs::File,
}

impl Run {
    pub fn start(root: &Path) -> Result<Run, String> {
        let mine = root.join("decks").join(MINE);
        ensure_plain_folder(&mine, "decks/mine")?;
        let dir = unsaved_dir(&mine)?;
        sweep_locks(&dir);
        let pid = std::process::id();
        let mut ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
        loop {
            let id = format!("{pid}-{ms}");
            match std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(format!("{id}{LOCK_END}"))) {
                Ok(lock) => {
                    lock.try_lock().map_err(|e| format!("decks/mine/.unsaved can't be locked: {e}"))?;
                    return Ok(Run { dir, id, next: 1, lock });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => ms += 1,
                Err(e) => return Err(format!("decks/mine/.unsaved can't be written: {e}")),
            }
        }
    }

    /// A file of this run's own, for a deck that is about to have unsaved changes.
    pub fn new_slot(&mut self) -> u64 {
        self.next += 1;
        self.next - 1
    }

    fn path(&self, slot: u64) -> PathBuf {
        self.dir.join(format!("{}-{slot}", self.id))
    }

    /// Whether what the run keeps is still there: the folder, the lock file (the same file this run
    /// holds the lock on) and, with a `slot`, its file holding `bytes`.
    pub fn check(&self, slot: Option<u64>, bytes: &[u8]) -> Check {
        let lock_here = std::fs::metadata(self.dir.join(format!("{}{LOCK_END}", self.id)))
            .and_then(|path| self.lock.metadata().map(|held| same_inode(&path, &held)))
            .unwrap_or(false);
        if !self.dir.is_dir() || !lock_here {
            return Check::Rebuild;
        }
        match slot {
            Some(slot) if std::fs::read(self.path(slot)).ok().as_deref() != Some(bytes) => Check::Rewrite,
            _ => Check::Fine,
        }
    }

    /// Writes the unsaved changes of the deck in `slot`, through a temporary file renamed into
    /// place.
    pub fn write(&self, slot: u64, bytes: &[u8]) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let temp = self.dir.join(format!(".{}-{slot}.tmp", self.id));
        std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp)
            .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
            .and_then(|()| std::fs::rename(&temp, self.path(slot)))
            .map_err(|e| {
                let _ = std::fs::remove_file(&temp);
                e.to_string()
            })
    }

    /// Takes the deck's unsaved changes away: it was saved, or left, or is back to what it was.
    pub fn clear(&self, slot: u64) {
        let _ = std::fs::remove_file(self.path(slot));
    }

    /// Takes over an offered file of a run that isn't going any more, as a file of this run. Fails
    /// when the file is gone (another run took it) or its run is going.
    pub fn adopt(&mut self, id: &str) -> std::io::Result<u64> {
        check_file_name(id)?;
        if run_alive(&self.dir, run_of(id)) {
            return Err(std::io::Error::other("that run is still going"));
        }
        let slot = self.new_slot();
        std::fs::rename(self.dir.join(id), self.path(slot)).map(|()| slot)
    }
}

#[cfg(unix)]
fn same_inode(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    a.dev() == b.dev() && a.ino() == b.ino()
}

#[cfg(not(unix))]
fn same_inode(_: &std::fs::Metadata, _: &std::fs::Metadata) -> bool {
    true
}

fn check_file_name(id: &str) -> std::io::Result<()> {
    if id.is_empty() || id.contains(['/', '\\']) || id.starts_with('.') {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("{id:?} isn't a file of unsaved changes")));
    }
    Ok(())
}

/// Takes away the lock files of runs that ended and left no unsaved file, once they are a while old.
fn sweep_locks(dir: &Path) {
    let files: Vec<String> =
        std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    for lock in files.iter().filter(|f| f.ends_with(LOCK_END)) {
        let run = lock.trim_end_matches(LOCK_END);
        let old = std::fs::metadata(dir.join(lock))
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age.as_secs() > 60));
        if old && !run_alive(dir, run) && !files.iter().any(|f| !f.ends_with(LOCK_END) && run_of(f) == run) {
            let _ = std::fs::remove_file(dir.join(lock));
        }
    }
}

/// The deck an unsaved file is named for, in the words it is kept under.
fn unsaved_name(bytes: &[u8]) -> String {
    let name = split_header(bytes).0.name.unwrap_or_default();
    let name = nearest_name(&name).map_or(name, |(nearest, _)| nearest);
    format!("{} (unsaved)", if name.is_empty() { "Deck".to_owned() } else { name })
}

/// Moves an offered unsaved file to `decks/mine/deleted/`, under the deck's name, so Throw away
/// loses nothing. A file of a run that is still going stays.
pub fn discard_unsaved(root: &Path, id: &str) -> std::io::Result<()> {
    check_file_name(id)?;
    let mine = root.join("decks").join(MINE);
    let dir = mine.join(UNSAVED);
    if run_alive(&dir, run_of(id)) {
        return Err(std::io::Error::other("that run is still going"));
    }
    let path = dir.join(id);
    let bytes = std::fs::read(&path)?;
    let deleted = mine.join(DELETED);
    plain_folder(&deleted, "decks/mine/deleted").map_err(std::io::Error::other)?;
    ensure_plain_folder(&deleted, "decks/mine/deleted").map_err(std::io::Error::other)?;
    let claimed = claim_free_name(&deleted, &unsaved_name(&bytes))?;
    std::fs::rename(&path, &claimed).inspect_err(|_| {
        let _ = std::fs::remove_file(&claimed);
    })
}
