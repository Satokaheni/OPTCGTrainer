//! Deck rules, in plain words: whether a deck is legal and, when it isn't, why not. The rules are
//! the sim's own (`ValidateDeck`), read from the card set's `rules.json`.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::def::{CardDb, CardDef, CardKind, Color};
use crate::rules::Format;

const DECK_SIZE: u32 = 50;
const COPY_LIMIT: u32 = 4;
/// The sim's name for the format Standard.
const STANDARD_FORMAT: &str = "Western";
const UNLIMITED_LINE: &str = "// Unlimited";
/// Written first when no Leader is chosen yet, so the first card isn't read back as the Leader.
const NO_LEADER_LINE: &str = "// No Leader yet";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeckFormat {
    /// The sim's Western format: its banned cards, sets, blocks and pairs, and what a Leader refuses.
    #[default]
    Standard,
    /// Size, copies, color and one Leader still hold. Nothing is banned.
    Unlimited,
}

/// A deck as a person builds it: possibly unfinished, possibly not legal, with card numbers the
/// card list may not know. The sim's own text is its file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckList {
    pub format: DeckFormat,
    pub leader: Option<String>,
    pub cards: Vec<(String, u8)>,
}

enum Line {
    Blank,
    Comment(String),
    /// A DON!! line: the sim writes them and the deck doesn't hold them.
    Skipped,
    /// The cards of the line; the flag is true when the line wrote no count (one card number).
    Entries(Vec<(String, u32)>, bool),
    /// A line that holds a count and nothing else: it probably belongs to the card on the next line.
    CountOnly,
    Unreadable,
}

/// One card never holds more copies than this in a list.
const MOST_COPIES: u32 = 99;

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_times(c: char) -> bool {
    matches!(c, 'x' | 'X' | '\u{d7}')
}

fn skip_ws(s: &[char], mut at: usize) -> usize {
    while s.get(at).is_some_and(|c| c.is_whitespace()) {
        at += 1;
    }
    at
}

/// The digits at `at`, counted up to four: no count or card number has more, and a longer run
/// would make every look at it cost its whole length.
fn digit_run(s: &[char], at: usize) -> usize {
    s[at.min(s.len())..].iter().take(4).take_while(|c| c.is_ascii_digit()).count()
}

fn trim_end(s: &[char]) -> &[char] {
    &s[..s.iter().rposition(|c| !c.is_whitespace()).map_or(0, |i| i + 1)]
}

fn value_of(digits: &[char]) -> u32 {
    digits.iter().fold(0u32, |n, c| (n * 10 + c.to_digit(10).unwrap_or(0)).min(1000))
}

fn trimmed(s: &[char]) -> &[char] {
    let start = skip_ws(s, 0);
    let end = s.iter().rposition(|c| !c.is_whitespace()).map_or(start, |i| i + 1);
    &s[start..end.max(start)]
}

/// The card number whose first letter is at `at`, and where it ends: 1 to 4 letters, up to two
/// digits, a dash and three digits (or `P-JOK`), then an art suffix such as `_p1` if there is one.
/// No number starts with an `x`: a count's `x` stands right before it. What follows it is for the
/// caller to judge.
fn id_at(s: &[char], at: usize) -> Option<(String, usize)> {
    let letters = s[at..].iter().take(5).take_while(|c| c.is_ascii_alphabetic()).count();
    let digits = digit_run(s, at + letters);
    let dash = at + letters + digits;
    if !(1..=4).contains(&letters) || digits > 2 || is_times(s[at]) || s.get(dash) != Some(&'-') {
        return None;
    }
    let tail = s.get(dash + 1..dash + 4)?;
    let joker = letters == 1 && digits == 0 && s[at].eq_ignore_ascii_case(&'p') && tail.iter().collect::<String>().eq_ignore_ascii_case("jok");
    if !joker && !tail.iter().all(char::is_ascii_digit) {
        return None;
    }
    let mut end = dash + 4;
    if s.get(end) == Some(&'_') && s.get(end + 1).is_some_and(|&c| c.is_ascii_alphabetic() && !is_times(c)) {
        let suffix_digits = digit_run(s, end + 2);
        if (1..=2).contains(&suffix_digits) {
            end += 2 + suffix_digits;
        }
    }
    Some((s[at..dash + 4].iter().collect::<String>().to_ascii_uppercase(), end))
}

/// Whether nothing that belongs to a word follows the card number that ends at `end`.
fn closed(s: &[char], end: usize) -> bool {
    s.get(end).is_none_or(|&c| !is_word(c))
}

/// The count that starts at `at`, written first: marked (`4x`, `4 x`, one to 99, up to three
/// digits) or plain (one digit, 1 to 9, then a space).
#[derive(Clone, Copy)]
struct Count {
    value: u32,
    marked: bool,
    /// Where the count ends: after the `x`, or after the digit.
    after: usize,
}

fn counts_at(s: &[char], at: usize) -> Vec<Count> {
    let run = digit_run(s, at);
    let mut found = Vec::new();
    if run == 0 {
        return found;
    }
    let value = value_of(&s[at..at + run]);
    let x = skip_ws(s, at + run);
    if run <= 3 && (1..=99).contains(&value) && s.get(x).is_some_and(|&c| is_times(c)) {
        found.push(Count { value, marked: true, after: x + 1 });
    }
    if run == 1 && value >= 1 && s.get(at + 1).is_some_and(|c| c.is_whitespace() || *c == ',') {
        found.push(Count { value, marked: false, after: at + 1 });
    }
    found
}

/// The count written the other way round, at the start of a line: `x4`, `x 4`.
fn count_x_first(s: &[char]) -> Option<Count> {
    if !s.first().is_some_and(|&c| is_times(c)) {
        return None;
    }
    let start = skip_ws(s, 1);
    let run = digit_run(s, start);
    let value = value_of(&s[start..start + run]);
    ((1..=3).contains(&run) && (1..=99).contains(&value)).then_some(Count { value, marked: true, after: start + run })
}

/// The counts a line may start with: `4x`, `4 x`, `4 `, `4,`, or `x4`.
fn counts_first(s: &[char]) -> Vec<Count> {
    let mut found = counts_at(s, 0);
    found.extend(count_x_first(s));
    found
}

/// The count `x4`, `x 4`, `4x` or `4 x`, the whole of `t`.
fn marked_count(t: &[char]) -> Option<u32> {
    let value = |digits: &[char]| {
        let value = value_of(digits);
        ((1..=3).contains(&digits.len()) && digits.iter().all(char::is_ascii_digit) && (1..=99).contains(&value)).then_some(value)
    };
    if t.first().is_some_and(|&c| is_times(c)) {
        value(&t[skip_ws(t, 1)..])
    } else if t.last().is_some_and(|&c| is_times(c)) {
        value(trim_end(&t[..t.len() - 1]))
    } else {
        None
    }
}

/// Where a marked count ends the text `t` (`x4`, `x 4`, `4x`, `4 x`, after a space), and its value.
fn trailing_marked_count(t: &[char]) -> Option<(usize, u32)> {
    let start = if t.last().is_some_and(|&c| is_times(c)) {
        let body = trim_end(&t[..t.len() - 1]);
        body.len().checked_sub(body.iter().rev().take(4).take_while(|c| c.is_ascii_digit()).count())?
    } else {
        let digits = t.iter().rev().take(4).take_while(|c| c.is_ascii_digit()).count();
        let mut x = t.len().checked_sub(digits)?;
        while x > 0 && t[x - 1].is_whitespace() {
            x -= 1;
        }
        x.checked_sub(1)?
    };
    if start == 0 || !t[start - 1].is_whitespace() {
        return None;
    }
    marked_count(&t[start..]).map(|n| (start, n))
}

/// The count at the end of a card number: `x4`, one digit, or either in round or square brackets.
fn count_token(t: &[char]) -> Option<u32> {
    let close = match t.first()? {
        '(' => ')',
        '[' => ']',
        _ => return bare_count(t),
    };
    (t.len() >= 3 && t.last() == Some(&close)).then(|| bare_count(trimmed(&t[1..t.len() - 1]))).flatten()
}

fn bare_count(t: &[char]) -> Option<u32> {
    match t {
        [c @ '1'..='9'] => c.to_digit(10),
        _ => marked_count(t),
    }
}

/// A word that looks like a count: `x4`, `4x`, `4xName`, with brackets or a mark around it.
fn counts_like(word: &[char]) -> bool {
    let mark = |c: &char| "([{)]}.,:;!".contains(*c);
    let start = word.iter().position(|c| !mark(c)).unwrap_or(word.len());
    let end = word.iter().rposition(|c| !mark(c)).map_or(start, |i| i + 1).max(start);
    let all_digits = |part: &[char]| !part.is_empty() && part.iter().all(char::is_ascii_digit);
    match &word[start..end] {
        [first, rest @ ..] if is_times(*first) && all_digits(rest) => true,
        [rest @ .., last] if is_times(*last) && all_digits(rest) => true,
        glued => glued.iter().position(|c| !c.is_ascii_digit()).is_some_and(|at| at > 0 && is_times(glued[at])),
    }
}

/// Whether `name` is the name of a card: words and the usual marks, with a letter in it. Digits
/// only when `digits` (the line has a marked count), and then only as a word of their own or
/// inside a word with a letter in it, never one that reads as a count or a card number.
fn name_ok(name: &[char], digits: bool) -> bool {
    let name = trimmed(name);
    let is_letter = |c: char| c.is_alphabetic() && !c.is_numeric();
    if !name.iter().any(|&c| is_letter(c)) {
        return false;
    }
    for (i, &c) in name.iter().enumerate() {
        let ok = is_letter(c) || c.is_whitespace() || ".,'\u{2019}!&:?\"()\u{2022}-".contains(c) || (digits && c.is_ascii_digit());
        let next_to_digit = c == '-'
            && (i > 0 && name[i - 1].is_ascii_digit() || name.get(i + 1).is_some_and(char::is_ascii_digit));
        if !ok || next_to_digit {
            return false;
        }
    }
    if (0..name.len()).any(|i| name[i].is_ascii_alphabetic() && id_at(name, i).is_some()) {
        return false;
    }
    let words: Vec<&[char]> = name.split(|c| c.is_whitespace()).filter(|w| !w.is_empty()).collect();
    if matches!(words.as_slice(), [only] if is_lone_x(only)) || has_split_id(name) {
        return false;
    }
    words.iter().enumerate().all(|(i, word)| {
        let beside = |other: Option<&&[char]>| other.is_some_and(|w| is_digit_word(w));
        if is_lone_x(word) && (i > 0 && beside(words.get(i - 1)) || beside(words.get(i + 1))) {
            return false;
        }
        if !word.iter().any(char::is_ascii_digit) {
            return true;
        }
        if word.iter().any(|&c| is_letter(c)) {
            return !counts_like(word) && !digits_after_a_letter(word);
        }
        word.len() <= 4 && word.iter().all(char::is_ascii_digit)
    })
}

/// A word that is only an x, with or without marks around it.
fn is_lone_x(word: &[char]) -> bool {
    let mut core = word.iter().filter(|c| c.is_alphanumeric() || is_times(**c));
    matches!((core.next(), core.next()), (Some(&c), None) if is_times(c))
}

/// A word that is only digits, with or without marks around it.
fn is_digit_word(word: &[char]) -> bool {
    let mut core = word.iter().filter(|c| c.is_alphanumeric()).peekable();
    core.peek().is_some() && core.all(char::is_ascii_digit)
}

/// Whether a card number with a space in it stands in `name`: three digits, and in front of them,
/// past spaces and dashes, a set code such as `OP09`, or the `P` of a promo card. What stands
/// before the set code doesn't matter: `Shot,1xOP12 112` holds one too.
fn has_split_id(name: &[char]) -> bool {
    let digit = |i: usize| name.get(i).is_some_and(char::is_ascii_digit);
    (1..name.len()).any(|at| {
        if !digit(at) || digit(at - 1) || digit_run(name, at) != 3 {
            return false;
        }
        let gap = name[..at].iter().rev().take_while(|c| c.is_whitespace() || **c == '-').count();
        let code = &name[..at - gap];
        let digits = code.iter().rev().take_while(|c| c.is_ascii_digit()).count();
        // The set code can be split too: `EB 03 036`.
        let mut before = code[..code.len() - digits].iter().rev().skip_while(|c| digits > 0 && c.is_whitespace());
        let last = before.next();
        let letter = last.is_some_and(char::is_ascii_alphabetic);
        // A count may be glued to the `P`: `1xP 049`.
        let alone = match before.next() {
            Some(&c) if is_times(c) => before.next().is_none_or(|c| !c.is_alphabetic()),
            other => other.is_none_or(|c| !c.is_alphanumeric()),
        };
        let promo = digits == 0 && last.is_some_and(|c| c.eq_ignore_ascii_case(&'p')) && alone;
        gap > 0 && ((1..=2).contains(&digits) && letter || promo)
    })
}

/// Three digits or more somewhere after a letter of the word, as in `OP09095`.
fn digits_after_a_letter(word: &[char]) -> bool {
    let (mut letter, mut run) = (false, 0);
    for &c in word {
        if c.is_ascii_digit() {
            run += 1;
            if letter && run >= 3 {
                return true;
            }
        } else {
            run = 0;
            letter |= c.is_alphabetic();
        }
    }
    false
}

/// Shapes A and B: a count first, then the card number (a name may follow it), or a name and then
/// the card number alone or in brackets.
fn count_then_card(s: &[char], count: Count) -> Option<(String, u32)> {
    let after = count.after + usize::from(s.get(count.after) == Some(&','));
    let at = skip_ws(s, after);
    if let Some((id, end)) = id_at(s, at).filter(|&(_, end)| closed(s, end)) {
        let rest = &s[end..];
        if rest.is_empty() || (rest[0].is_whitespace() && name_ok(rest, count.marked)) {
            return Some((id, count.value));
        }
    }
    if at == after {
        return None;
    }
    let body = &s[at..];
    let (name, id) = match body.last()? {
        ')' | ']' => {
            let open = body.iter().rposition(|&c| c == '(' || c == '[')?;
            let inner = trimmed(&body[open + 1..body.len() - 1]);
            let (id, _) = id_at(inner, 0).filter(|&(_, end)| end == inner.len())?;
            (&body[..open], id)
        }
        _ => {
            let start = body.iter().rposition(|c| c.is_whitespace())? + 1;
            let (id, _) = id_at(body, start).filter(|&(_, end)| end == body.len())?;
            (&body[..start], id)
        }
    };
    name_ok(name, count.marked).then_some((id, count.value))
}

/// One piece of shape F: a count, then a card number with nothing glued to it.
fn count_and_card(s: &[char], at: usize) -> Option<(String, u32, usize)> {
    counts_at(s, at).into_iter().find_map(|count| {
        let (id, end) = id_at(s, skip_ws(s, count.after)).filter(|&(_, end)| closed(s, end))?;
        Some((id, count.value, end))
    })
}

/// Shape F: two or more pieces split by spaces, commas, semicolons or bars.
fn several_cards(s: &[char]) -> Option<Vec<(String, u32)>> {
    let mut found = Vec::new();
    let mut at = 0;
    loop {
        let (id, count, end) = count_and_card(s, at)?;
        found.push((id, count));
        if end == s.len() {
            return (found.len() >= 2).then_some(found);
        }
        at = (end..s.len()).find(|&i| !(s[i].is_whitespace() || matches!(s[i], ',' | ';' | '|')))?;
        if at == end {
            return None;
        }
    }
}

/// Shapes C and D: the card number first, then the count at the end, or a name and a marked count.
fn card_then_count(s: &[char]) -> Option<(String, u32)> {
    let (id, end) = id_at(s, 0)?;
    let rest = &s[end..];
    if rest.first().is_some_and(|&c| is_times(c)) {
        return marked_count(rest).map(|n| (id, n));
    }
    if !closed(s, end) {
        return None;
    }
    let token = match rest.first() {
        Some(c) if c.is_whitespace() => trimmed(rest),
        Some(',') => trimmed(&rest[1..]),
        Some(':') => return bare_count(trimmed(&rest[1..])).map(|n| (id, n)),
        _ => rest,
    };
    if let Some(n) = count_token(token) {
        return Some((id, n));
    }
    if !rest.first().is_some_and(|c| c.is_whitespace()) {
        return None;
    }
    let named = trimmed(rest);
    let (at, n) = trailing_marked_count(named)?;
    name_ok(&named[..at], true).then_some((id, n))
}

/// Shape E: one card number among words, with no other digit on the line.
fn one_card_in_words(s: &[char]) -> Option<(String, u32)> {
    let mut found = (0..s.len())
        .filter(|&i| s[i].is_ascii_alphabetic() && (i == 0 || !is_word(s[i - 1])))
        .filter_map(|i| id_at(s, i).filter(|&(_, end)| closed(s, end)).map(|(id, end)| (id, i, end)));
    let (id, start, end) = found.next()?;
    let alone = found.next().is_none() && s.iter().enumerate().all(|(i, c)| (start..end).contains(&i) || !c.is_numeric());
    alone.then_some((id, 1))
}

/// The cards a line holds, when it is one of the shapes and nothing else, and whether it wrote no
/// count (shape E).
fn entries(s: &[char]) -> Option<(Vec<(String, u32)>, bool)> {
    let counted = |card: Option<(String, u32)>| card.map(|c| (vec![c], false));
    counts_first(s)
        .into_iter()
        .find_map(|count| counted(count_then_card(s, count)))
        .or_else(|| several_cards(s).map(|cards| (cards, false)))
        .or_else(|| counted(card_then_count(s)))
        .or_else(|| one_card_in_words(s).map(|card| (vec![card], true)))
}

/// A line of nothing but a count: `4`, `4x`, `x4`.
fn count_only(s: &[char]) -> bool {
    let t = trimmed(s);
    ((1..=3).contains(&t.len()) && t.iter().all(char::is_ascii_digit)) || marked_count(t).is_some()
}

/// Whether the text holds a link.
fn has_link(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("://") || lower.contains("www.")
}

/// Whether the line, without its count and punctuation, says DON and nothing else.
fn says_don(line: &str) -> bool {
    let mut don = false;
    for word in line.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        let lower = word.to_lowercase();
        let after_count = lower.trim_start_matches(|c: char| c.is_ascii_digit());
        let core = if after_count.len() < lower.len() { after_count.strip_prefix('x').unwrap_or(after_count) } else { after_count };
        let before_count = core.trim_end_matches(|c: char| c.is_ascii_digit());
        let core = if before_count.len() < core.len() { before_count.strip_suffix('x').unwrap_or(before_count) } else { core };
        match core {
            "" | "x" => {}
            "don" if !don => don = true,
            _ => return false,
        }
    }
    don
}

fn read_line(line: &str) -> Line {
    let line = line.trim();
    if line.is_empty() {
        return Line::Blank;
    }
    if let Some(comment) = line.strip_prefix('/') {
        return Line::Comment(comment.trim_start_matches('/').trim().to_lowercase());
    }
    if has_link(line) {
        return Line::Unreadable;
    }
    let chars: Vec<char> = line.chars().collect();
    let body = match chars.first() {
        Some('-' | '*' | '\u{2022}') => &chars[skip_ws(&chars, 1)..],
        _ => &chars[..],
    };
    let found = entries(body).or_else(|| match body.split_last() {
        Some((',' | ';', rest)) => entries(rest).filter(|(cards, _)| cards.len() == 1),
        _ => None,
    });
    match found {
        Some((entries, bare)) => Line::Entries(entries, bare),
        None if says_don(line) => Line::Skipped,
        None if count_only(body) => Line::CountOnly,
        None => Line::Unreadable,
    }
}

/// The lines of the text: a line ends at `\r\n`, `\r` or `\n`.
fn lines_of(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let (mut lines, mut start, mut i) = (Vec::new(), 0, 0);
    while i < bytes.len() {
        if matches!(bytes[i], b'\r' | b'\n') {
            lines.push(&text[start..i]);
            if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// Puts the cards of one line in the deck: the first card of the read goes in the Leader's place
/// when it has one copy, the rest with the cards, joined to the same card's entry (`at` says
/// where each is). Returns false, with nothing put, when a card would then hold more than 99
/// copies in the list, the Leader's copy included.
fn place_line(list: &mut DeckList, at: &mut HashMap<String, usize>, leader_place_open: &mut bool, entries: Vec<(String, u32)>) -> bool {
    let mut open = *leader_place_open;
    let mut leader = None;
    let mut adds: Vec<(String, u32)> = Vec::new();
    let mut slot: HashMap<&str, usize> = HashMap::new();
    for (id, count) in &entries {
        if std::mem::take(&mut open) && *count == 1 {
            leader = Some(id.clone());
            continue;
        }
        match slot.get(id.as_str()) {
            Some(&i) => adds[i].1 += count,
            None => {
                slot.insert(id, adds.len());
                adds.push((id.clone(), *count));
            }
        }
    }
    let leader_now = leader.as_ref().or(list.leader.as_ref());
    let fits = |(id, count): &(String, u32)| {
        let held = at.get(id).map_or(0, |&i| u32::from(list.cards[i].1));
        held + u32::from(leader_now == Some(id)) + count <= MOST_COPIES
    };
    if !adds.iter().all(fits) {
        return false;
    }
    *leader_place_open = open;
    if leader.is_some() {
        list.leader = leader;
    }
    for (id, count) in adds {
        match at.get(&id) {
            Some(&i) => list.cards[i].1 += count as u8,
            None => {
                at.insert(id.clone(), list.cards.len());
                list.cards.push((id, count as u8));
            }
        }
    }
    true
}

impl DeckList {
    /// Reads the sim's deck lines and a few more shapes, each of them the whole line and nothing
    /// else: a count and a card number (`4xID`, `4 x ID`, `4 ID`, with a name after the number or
    /// before it), a card number and a count (`IDx4`, `ID x4`, `ID 4`, `ID (4)`, `ID name x4`),
    /// one card number among words, or several `4xID` on a line. Any other line is returned as
    /// written, with no guess at a count. The first card with one copy goes in the Leader's place.
    /// Skipped, and not returned: blank, `/` and DON!! lines.
    pub fn read(text: &str) -> (DeckList, Vec<String>) {
        let (list, unread) = DeckList::read_numbered(text);
        (list, unread.into_iter().map(|(_, line)| line).collect())
    }

    /// `read`, with the number (from 1) of each line it couldn't read.
    pub fn read_numbered(text: &str) -> (DeckList, Vec<(usize, String)>) {
        let mut list = DeckList::default();
        let mut unread = Vec::new();
        let mut at = HashMap::new();
        let mut leader_place_open = true;
        let mut after_count = false;
        for (n, line) in lines_of(text.trim_start_matches('\u{feff}')).into_iter().enumerate() {
            let read = read_line(line);
            let counted_before = if matches!(read, Line::Blank) { after_count } else { std::mem::take(&mut after_count) };
            match read {
                Line::Blank | Line::Skipped => {}
                Line::Comment(comment) => match comment.as_str() {
                    "unlimited" => list.format = DeckFormat::Unlimited,
                    "standard" => list.format = DeckFormat::Standard,
                    "no leader yet" => leader_place_open = false,
                    _ => {}
                },
                Line::CountOnly => {
                    after_count = true;
                    unread.push((n + 1, line.trim().to_owned()));
                }
                Line::Unreadable => unread.push((n + 1, line.trim().to_owned())),
                Line::Entries(_, true) if counted_before => unread.push((n + 1, line.trim().to_owned())),
                Line::Entries(entries, _) => {
                    if !place_line(&mut list, &mut at, &mut leader_place_open, entries) {
                        unread.push((n + 1, line.trim().to_owned()));
                    }
                }
            }
        }
        (list, unread)
    }

    /// Puts the first Leader in the Leader's place. A pasted list may name it anywhere.
    pub fn with_leader_first(mut self, db: &CardDb) -> DeckList {
        let is_leader = |id: &str| db.idx(id).is_some_and(|i| db.def(i).kind == CardKind::Leader);
        if self.leader.as_deref().is_some_and(is_leader) {
            return self;
        }
        let Some(at) = self.cards.iter().position(|(id, n)| *n > 0 && is_leader(id)) else {
            return self;
        };
        let id = self.cards[at].0.clone();
        if self.cards[at].1 > 1 {
            self.cards[at].1 -= 1;
        } else {
            self.cards.remove(at);
        }
        if let Some(old) = self.leader.replace(id) {
            match self.cards.iter_mut().find(|(known, n)| *known == old && u32::from(*n) < MOST_COPIES) {
                Some(entry) => entry.1 += 1,
                None => self.cards.insert(0, (old, 1)),
            }
        }
        self
    }

    /// What a deck file holds: the sim's lines, the Leader first, under a comment line the sim
    /// skips when the format isn't Standard.
    pub fn file_text(&self) -> String {
        let mut out = String::new();
        if self.format == DeckFormat::Unlimited {
            out += UNLIMITED_LINE;
            out += "\n";
        }
        if self.leader.is_none() && self.cards.iter().find(|(_, n)| *n > 0).is_some_and(|(_, n)| *n == 1) {
            out += NO_LEADER_LINE;
            out += "\n";
        }
        out + &self.copy_text()
    }

    /// Only the `NxID` lines: what a saved game stores. The sim reads one digit before the `x`, so
    /// a card with more than 9 copies takes several lines, 9x and then the rest. `read` adds them up.
    pub fn copy_text(&self) -> String {
        let mut out = String::new();
        if let Some(leader) = &self.leader {
            let _ = writeln!(out, "1x{leader}");
        }
        for (id, count) in self.cards.iter().filter(|(_, n)| *n > 0) {
            let mut left = *count;
            while left > 0 {
                let line = left.min(9);
                let _ = writeln!(out, "{line}x{id}");
                left -= line;
            }
        }
        out
    }
}

fn standard_rules(db: &CardDb) -> Option<&Format> {
    db.rules().formats.iter().find(|f| f.name == STANDARD_FORMAT)
}

fn set_of(id: &str) -> &str {
    id.split('-').next().unwrap_or(id)
}

/// The card's block: its own when above 0, else its set's.
fn block_of(card: &CardDef, db: &CardDb) -> u16 {
    if card.block_override > 0 {
        card.block_override
    } else {
        db.rules().blocks.get(set_of(&card.id)).copied().unwrap_or(0)
    }
}

/// Whether Standard bans the card itself, its set or its block. Pairs are another rule.
pub fn banned(card: &CardDef, format: DeckFormat, db: &CardDb) -> bool {
    format == DeckFormat::Standard
        && standard_rules(db).is_some_and(|f| {
            f.banned_cards.contains(&card.id)
                || f.banned_sets.iter().any(|s| s == set_of(&card.id))
                || f.banned_blocks.contains(&block_of(card, db))
        })
}

fn color_name(color: Color) -> &'static str {
    match color {
        Color::Red => "red",
        Color::Green => "green",
        Color::Blue => "blue",
        Color::Purple => "purple",
        Color::Black => "black",
        Color::Yellow => "yellow",
    }
}

fn in_leaders_colors(leader_colors: &[Color], card: &CardDef) -> bool {
    card.colors.first().is_some_and(|color| leader_colors.contains(color))
}

/// Whether a Leader allows the card: the card's first color is one of the Leader's, and in
/// Standard the Leader doesn't refuse it.
pub fn fits_leader(leader: &CardDef, card: &CardDef, format: DeckFormat, db: &CardDb) -> bool {
    card.kind != CardKind::Leader
        && in_leaders_colors(&leader.colors, card)
        && (format == DeckFormat::Unlimited
            || !db.rules().leader_refuses.get(&leader.id).is_some_and(|refused| refused.contains(&card.id)))
}

/// Every ability of the card asks for another Leader: another name or another type.
pub fn idle_under(leader: &CardDef, card: &CardDef) -> bool {
    !card.actions.is_empty()
        && card.actions.iter().all(|a| {
            let p = &a.proc;
            let name = !p.leader_name_required.is_empty()
                && !p.leader_name_required.iter().any(|n| leader.name == *n || leader.extra_names.contains(n));
            let category = !p.leader_category_required.is_empty()
                && !p.leader_category_required.iter().any(|c| leader.categories.contains(c));
            name || category
        })
}

fn named(db: &CardDb, id: &str) -> String {
    db.idx(id).map_or_else(|| id.to_owned(), |i| format!("{} ({id})", db.def(i).name))
}

/// Why the deck isn't legal, in plain words. Empty means it is.
pub fn problems(list: &DeckList, db: &CardDb) -> Vec<String> {
    let mut entries: Vec<(&str, u32)> = Vec::new();
    for (id, count) in list.leader.iter().map(|id| (id, 1)).chain(list.cards.iter().map(|(id, n)| (id, u32::from(*n)))) {
        match entries.iter_mut().find(|(known, _)| known == id) {
            Some(entry) => entry.1 += count,
            None => entries.push((id, count)),
        }
    }
    let defs: Vec<(&str, u32, Option<&CardDef>)> =
        entries.iter().map(|&(id, n)| (id, n, db.idx(id).map(|i| db.def(i)))).collect();
    let is_leader = |def: &Option<&CardDef>| def.is_some_and(|d| d.kind == CardKind::Leader);

    let mut found = Vec::new();
    let has_leader = defs.iter().any(|(_, _, def)| is_leader(def));
    let unknown_in_leaders_place = !has_leader && list.leader.as_deref().is_some_and(|id| db.idx(id).is_none());
    let others: u32 =
        defs.iter().filter(|(_, _, def)| !is_leader(def)).map(|&(_, n, _)| n).sum::<u32>() - u32::from(unknown_in_leaders_place);
    if others != DECK_SIZE {
        found.push(format!("{others} of {DECK_SIZE} cards"));
    }
    let leaders: Vec<&CardDef> = defs.iter().filter(|(_, _, d)| is_leader(d)).filter_map(|&(_, _, d)| d).collect();
    let leader_count: u32 = defs.iter().filter(|(_, _, d)| is_leader(d)).map(|&(_, n, _)| n).sum();
    match leader_count {
        0 => found.push("No Leader".to_owned()),
        1 => {}
        n => found.push(format!("{n} Leaders")),
    }

    let standard = list.format == DeckFormat::Standard;
    let format = standard.then(|| standard_rules(db)).flatten();
    if standard && format.is_none() {
        found.push("The card list has no Standard rules".to_owned());
    }
    let leader_colors: Vec<Color> = leaders.iter().flat_map(|l| l.colors.iter().copied()).collect();
    for &(id, count, def) in &defs {
        let Some(card) = def else {
            found.push(format!("{id} isn't in the card list"));
            continue;
        };
        if banned(card, list.format, db) {
            found.push(format!("{} is banned in Standard", named(db, id)));
        }
        if count > COPY_LIMIT && !db.rules().any_number.contains(id) {
            found.push(format!("{count} copies of {} ({id})", card.name));
        }
        if card.kind == CardKind::Leader {
            continue;
        }
        if !leaders.is_empty() && !in_leaders_colors(&leader_colors, card) {
            let mut names: Vec<&str> = leader_colors.iter().map(|&c| color_name(c)).collect();
            names.dedup();
            found.push(format!("{} isn't {}", named(db, id), names.join(" or ")));
        }
        if standard {
            for leader in &leaders {
                if db.rules().leader_refuses.get(&leader.id).is_some_and(|refused| refused.contains(id)) {
                    found.push(format!("{} can't use {}", leader.name, named(db, id)));
                }
            }
        }
    }
    if let Some(format) = format {
        let held = |id: &str| entries.iter().any(|&(known, n)| known == id && n > 0);
        for (first, second) in &format.banned_pairs {
            if held(first) && held(second) {
                found.push(format!("{} can't be in a deck with {}", named(db, first), named(db, second)));
            }
        }
    }
    found
}
