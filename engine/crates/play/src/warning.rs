//! The words of the warning before an Event that would do nothing (the new-pages plan, task 9b). They come
//! from the card's own printed words: the price is what stands before the colon of its [Main] or [Counter], the
//! condition the "If ..." that follows.

use optcg_core::Uid;
use optcg_core::effects::EventNothing;

/// The warning of one option of mine: which card, why, and the words the question says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventWarned {
    pub card: Uid,
    pub counter: bool,
    pub why: EventNothing,
    pub text: String,
}

/// What the question says before the Event `name`, whose printed `effect` reads as given, is played for
/// nothing. `counter` says which of its [Main] and [Counter] is played.
pub fn event_words(name: &str, why: EventNothing, counter: bool, effect: &str) -> String {
    let part = part_of(effect, counter);
    let cause = match why {
        EventNothing::Condition => match condition_of(part) {
            Some(condition) => format!("Its condition isn't met ({condition}), so {name} would do nothing."),
            None => format!("Its condition isn't met, so {name} would do nothing."),
        },
        EventNothing::Price | EventNothing::NothingToPay => match price_of(part) {
            Some(price) => format!("You can't {price}, so {name} would do nothing."),
            None => format!("You can't pay its price, so {name} would do nothing."),
        },
    };
    format!("{cause} You would still pay its cost and trash it. Play it anyway?")
}

/// The words of the [Main] or the [Counter] of `effect`, after its tag and up to the next [Main] or [Counter].
fn part_of(effect: &str, counter: bool) -> &str {
    let (tag, other) = if counter { ("[Counter]", "[Main]") } else { ("[Main]", "[Counter]") };
    let Some(at) = effect.find(tag) else { return "" };
    let rest = &effect[at + tag.len()..];
    let rest = rest.strip_prefix('/').and_then(|r| r.find(']').map(|i| &r[i + 1..])).unwrap_or(rest);
    let end = rest.find(other).unwrap_or(rest.len());
    rest[..end].trim()
}

/// The price: what stands before the colon, put as something you can't do. "DON!! −1" can't be paid, the rest can't
/// be done ("trash 2 cards from the top of your deck").
fn price_of(part: &str) -> Option<String> {
    if part.starts_with("If ") {
        return None;
    }
    let (price, _) = part.split_once(':')?;
    let price = without_reminders(price);
    let mut price = price.trim().replace(", You may ", " and ").replace(" You may ", " ");
    if let Some(rest) = price.strip_prefix("You may ") {
        price = rest.to_owned();
    }
    let price = price.trim_end_matches(['.', ',']).trim().to_owned();
    if price.is_empty() {
        return None;
    }
    if price.starts_with("DON!!") {
        return Some(format!("pay {}", price.replacen(", ", " and ", 1)));
    }
    Some(lowered(&price))
}

/// The condition: the "If ..." up to its comma, from after the price when there is one.
fn condition_of(part: &str) -> Option<String> {
    let body = part.split_once(':').map_or(part, |(_, after)| after).trim();
    let clause = body.strip_prefix("If ")?;
    let end = clause.find(", ").unwrap_or(clause.len());
    Some(format!("if {}", clause[..end].trim_end_matches('.')))
}

/// `text` without the reminders in parentheses.
fn without_reminders(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u32;
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// `text` with its first letter lower case, unless its first word is a name or a sign: "K.O.", "DON!!".
fn lowered(text: &str) -> String {
    let first = text.split(' ').next().unwrap_or("");
    if first.chars().skip(1).any(|c| c.is_uppercase() || c == '.' || c == '!') {
        return text.to_owned();
    }
    let mut chars = text.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}
