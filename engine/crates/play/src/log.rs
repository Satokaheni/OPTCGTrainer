//! The play log: what happened, in the engine's words, and who chose what.

use optcg_core::{DonSpot, Event, Game, Seat, ZoneKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKind {
    /// What the engine says happened, from my point of view.
    Event,
    MyChoice,
    /// The bot's pick. Its label can name the bot's hidden cards, so only show-everything shows it.
    BotChoice,
    Flag,
    Result,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub text: String,
    pub kind: LogKind,
    /// Whether the simple log keeps this line: turns, mulligans, plays, reveals, cards moved by
    /// effects, battles, effects beginning, flags and the result.
    pub key: bool,
    /// The line opens a move: it is the choice's own line, or, for a DON!! of a price, the line of
    /// its result. A replay finds the moves of a file by it.
    pub opens: bool,
    /// The name of the card a bot's line leaves out because Zach doesn't know it: its answer to a [Trigger] question, or its
    /// pick of such a question at an order question. Never shown or saved: a replay compares it with the card an old
    /// answer of update 10 named (`replay::old_trigger_answer`).
    pub hidden: Option<String>,
}

/// The lines the screen may show: the bot's choices only with show-everything on.
pub fn visible_log(log: &[LogLine], show_all: bool) -> Vec<&LogLine> {
    log.iter()
        .filter(|line| show_all || line.kind != LogKind::BotChoice)
        .collect()
}

/// The simple log: only the key lines of `lines`, in order.
pub fn simple_log(lines: Vec<&LogLine>) -> Vec<&LogLine> {
    lines.into_iter().filter(|line| line.key).collect()
}

/// Each run of identical lines once, with its length, for display. The log itself is unchanged.
pub fn collapse_repeats(lines: Vec<&LogLine>) -> Vec<(&LogLine, usize)> {
    let mut runs: Vec<(&LogLine, usize)> = Vec::new();
    for line in lines {
        match runs.last_mut() {
            Some((last, n)) if last.text == line.text => *n += 1,
            _ => runs.push((line, 1)),
        }
    }
    runs
}

/// A shown line: its text, with `(×n)` after a run of `n` repeats.
pub fn counted(line: &LogLine, n: usize) -> String {
    if n > 1 {
        format!("{} (×{n})", line.text)
    } else {
        line.text.clone()
    }
}

/// `event`'s line for `me`: the engine's words (`Event::describe`), reworded where they read
/// roughly (ruling R41). `batch` is every event of its move.
pub fn event_text(event: &Event, batch: &[Event], game: &Game, me: Seat) -> String {
    match *event {
        Event::Moved {
            uid,
            from: ZoneKind::Deck,
            to: ZoneKind::Deck,
            visible_to,
        } => put_back_text(game, me, uid, visible_to[me.index()], batch),
        Event::LifeTaken { uid, top, .. } => {
            // The simple log drops the move of the same card, so the line names it when the reader
            // knows it (face up, or Law's); the opponent's face-down card stays "the top card".
            let named = batch.iter().any(|e| matches!(*e, Event::Moved { uid: u, visible_to, .. } if u == uid && visible_to[me.index()]));
            let owner = game.card(uid).owner;
            let end = if top { "top" } else { "bottom" };
            let (who, whose) = if owner == me { ("You", "your") } else { ("Your opponent", "their") };
            if named {
                let name = &game.db().def(game.card(uid).card).name;
                format!("{who} added {name}, the {end} card of {whose} Life cards, to {whose} hand.")
            } else {
                format!("{who} added the {end} card of {whose} Life cards to {whose} hand.")
            }
        }
        Event::DonReturned { seat, n } => {
            let whose = if seat == me {
                "your"
            } else {
                "your opponent's"
            };
            format!("{n} DON!! on {whose} cards went back to the cost area, rested.")
        }
        Event::DonToDeck { spot } => {
            let seat = match spot {
                DonSpot::Active { seat, .. } | DonSpot::Rested { seat, .. } => seat,
                DonSpot::Given(uid) => game.card(uid).owner,
            };
            let kind = crate::step::don_kind(game, spot);
            if seat == me {
                format!("You returned 1 {kind} to your DON!! deck.")
            } else {
                format!("Your opponent returned 1 {kind} to their DON!! deck.")
            }
        }
        Event::Frozen { uid } => {
            let name = &game.db().def(game.card(uid).card).name;
            format!("{name} will not become active in {} next Refresh Phase.", refresh_of(game.card(uid).owner, me))
        }
        Event::DonFrozen { seat } => format!(
            "One of {} rested DON!! will not become active in {} next Refresh Phase.",
            if seat == me { "your" } else { "your opponent's" },
            refresh_of(seat, me)
        ),
        _ => event.describe(game, me),
    }
}

/// "your" or "your opponent's", for the owner of what a hold lasts for.
fn refresh_of(owner: Seat, me: Seat) -> &'static str {
    if owner == me { "your" } else { "your opponent's" }
}

/// "You put Mohji at the bottom of your deck." The end is read from where the card lies now:
/// among the last cards of the deck, as many as this move put back there, is the bottom; among
/// as many first cards, the top. Anywhere else, the card went "back in" the deck.
fn put_back_text(
    game: &Game,
    me: Seat,
    uid: optcg_core::Uid,
    seen: bool,
    batch: &[Event],
) -> String {
    let owner = game.card(uid).owner;
    let put_back = batch
        .iter()
        .filter(|e| {
            matches!(e, Event::Moved { uid: u, from: ZoneKind::Deck, to: ZoneKind::Deck, .. }
                if game.card(*u).owner == owner)
        })
        .count();
    let deck = game.zone(owner, ZoneKind::Deck);
    let (who, whose) = if owner == me {
        ("You", "your")
    } else {
        ("Your opponent", "their")
    };
    let card = if seen {
        game.db().def(game.card(uid).card).name.clone()
    } else {
        "a card".to_owned()
    };
    let place = match deck.iter().position(|&(u, _)| u == uid) {
        Some(at) if at + put_back >= deck.len() => format!("at the bottom of {whose} deck"),
        Some(at) if at < put_back => format!("on top of {whose} deck"),
        _ => format!("back in {whose} deck"),
    };
    format!("{who} put {card} {place}.")
}
