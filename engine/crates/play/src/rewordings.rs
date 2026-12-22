//! The log words that were changed on purpose since games were saved, so that a saved game still
//! replays when only its words differ from what the engine writes now (ruling R70).
//!
//! A rule is an old pattern and the new patterns the same line may have become. A pattern is
//! plain text with placeholders in braces: `{card}` and `{name}` stand for any text, `{n}` for a
//! count and `{power}` for a signed number. A placeholder that is in the old pattern and in the
//! new one must stand for the same text in both lines, so a rule never lets through a line about
//! other cards or other numbers. One in the new pattern alone (a word the old line didn't say)
//! stands for anything of its kind.
//!
//! Only words go here: the same event, about the same cards and numbers, at the same place in
//! the log. A change in what happened, the order of lines, or which cards are named is not a
//! rewording, and a game with such a change still stops there.

use std::sync::OnceLock;

/// One placeholder's text.
type Capture<'a> = (&'a str, &'a str);

/// Whether `saved`, a line a game was saved with, is `today`'s line in other words: some rule's
/// old pattern matches `saved` and one of its new patterns matches `today`, with the same text in
/// every placeholder both have.
pub fn reworded(saved: &str, today: &str) -> bool {
    rules().iter().any(|rule| rule.accepts(saved, today))
}

/// When log words are changed on purpose, add the old and new forms here, in the same change: a
/// game saved before it then still replays. Don't add a rule for a change in what the log says
/// happened, in the order of its lines, or in the cards it names.
///
/// The old line is the one in the saved file, without the " (only choice)" note of a line of mine.
/// Where an old line lost something the new ones say (an old put-back line didn't say top or
/// bottom), list every new form it may have become.
///
/// Rules don't chain: when a line listed here as a new form is reworded again, change it in its
/// rule as well, so files with the oldest form still reach today's words.
fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let mut rules = Vec::new();
        // The mulligan lines read "their" for my own seat (core, `Event::describe`).
        for what in ["kept", "redrew"] {
            rules.push(Rule::new(
                &format!("You {what} their opening hand."),
                &[&format!("You {what} your opening hand.")],
            ));
        }
        // Put-back lines said "moved {card} from the deck to the deck" (R41); each now says
        // where the card went, which the old line didn't.
        for (who, whose) in [("You", "your"), ("Your opponent", "their")] {
            rules.push(Rule::new(
                &format!("{who} moved {{card}} from the deck to the deck."),
                &[
                    &format!("{who} put {{card}} at the bottom of {whose} deck."),
                    &format!("{who} put {{card}} on top of {whose} deck."),
                    &format!("{who} put {{card}} back in {whose} deck."),
                ],
            ));
        }
        // Returning DON!! (R41).
        rules.push(Rule::new(
            "{n} DON!! given to you cards went back to the cost area, rested.",
            &["{n} DON!! on your cards went back to the cost area, rested."],
        ));
        rules.push(Rule::new(
            "{n} DON!! given to your opponent cards went back to the cost area, rested.",
            &["{n} DON!! on your opponent's cards went back to the cost area, rested."],
        ));
        // The words of a choice, mine or the bot's (R41 and the step's verb).
        for who in ["You", "Bot"] {
            rules.push(Rule::new(
                &format!("{who}: Redraw 5 cards (once)"),
                &[&format!("{who}: Mulligan")],
            ));
            for (old, new) in [
                ("ConfirmRevealedCard", "Confirm the reveal"),
                ("TakeTopLife", "Take the top Life card"),
                ("TakeBottomLife", "Take the bottom Life card"),
                ("TopDeckToTop", "Place them on top of the deck"),
                ("TopDeckToBottom", "Place them at the bottom of the deck"),
            ] {
                rules.push(Rule::new(
                    &format!("{who}: Choose ButtonChoiceType.{old}"),
                    &[&format!("{who}: {new}")],
                ));
            }
            // A card chosen for an effect: the old label only said "Choose"; the new one says
            // what the choice does to the card.
            let said = [
                "Trash {card} to make room",
                "Play {card}",
                "Trash {card}",
                "Return {card} to the hand",
                "Add {card} to your hand",
                "Place {card} at the bottom of the deck",
                "Negate {card}'s effects",
                "Stop {card} from attacking",
                "Give {card} {power} power",
                "Give {card} [Unblockable]",
            ]
            .map(|label| format!("{who}: {label}"));
            rules.push(Rule::new(
                &format!("{who}: Choose {{card}}"),
                &said.iter().map(String::as_str).collect::<Vec<_>>(),
            ));
        }
        // Choices of mine the board now plays at once and says so (R37).
        rules.push(Rule::new(
            "You: Don't block",
            &["You have no Blocker that can block."],
        ));
        rules.push(Rule::new(
            "You: Done choosing",
            &[
                "{name}'s effect: no card can be chosen.",
                "The effect: no card can be chosen.",
            ],
        ));
        // A "no" to a question the board would not have asked again (R73): a file written with
        // Ask me again says it as a choice of mine.
        rules.push(Rule::new(
            "You: Don't use it",
            &["{name}'s effect wasn't used again: it would change nothing."],
        ));
        // The first of waiting effects that would all be skipped is taken by the board (R73).
        rules.push(Rule::new(
            "You: Resolve {name}'s effect first",
            &["{name}'s effect goes first: the order doesn't matter, none would be used again."],
        ));
        rules
    })
}

/// An old pattern and the new patterns its line may have become.
#[derive(Debug)]
pub struct Rule {
    old: Pattern,
    new: Vec<Pattern>,
}

impl Rule {
    /// A rule from its patterns. Panics on a pattern with an unknown placeholder, an unclosed
    /// brace, or two placeholders in a row, and when a new pattern lacks a placeholder of the old
    /// one (it would never be compared, and other cards or numbers could pass).
    pub fn new(old: &str, new: &[&str]) -> Rule {
        let old_pattern = Pattern::parse(old);
        let new_patterns: Vec<Pattern> = new.iter().map(|p| Pattern::parse(p)).collect();
        for (source, pattern) in new.iter().zip(&new_patterns) {
            for hole in old_pattern.holes() {
                assert!(
                    pattern.holes().contains(&hole),
                    "{source:?} lacks {{{}}}, which {old:?} has",
                    hole.name()
                );
            }
        }
        Rule {
            old: old_pattern,
            new: new_patterns,
        }
    }

    /// Whether `saved` matches the old pattern and `today` one of the new ones, with the same
    /// text in each placeholder that both have.
    pub fn accepts(&self, saved: &str, today: &str) -> bool {
        let before = self.old.matches(saved);
        if before.is_empty() {
            return false;
        }
        self.new.iter().any(|pattern| {
            pattern.matches(today).iter().any(|after| {
                before.iter().any(|then| {
                    after.iter().all(|(name, text)| {
                        then.iter()
                            .find(|(other, _)| other == name)
                            .is_none_or(|(_, was)| was == text)
                    })
                })
            })
        })
    }
}

#[derive(Debug)]
enum Piece {
    Text(String),
    Hole(Hole),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hole {
    /// Any text: a card's name, an effect's.
    Card,
    Name,
    /// A count: digits.
    N,
    /// A power change as the log prints it: "+2000" or "−3000".
    Power,
}

impl Hole {
    fn name(self) -> &'static str {
        match self {
            Hole::Card => "card",
            Hole::Name => "name",
            Hole::N => "n",
            Hole::Power => "power",
        }
    }

    fn fits(self, text: &str) -> bool {
        match self {
            Hole::Card | Hole::Name => !text.is_empty(),
            Hole::N => !text.is_empty() && text.chars().all(|c| c.is_ascii_digit()),
            Hole::Power => text
                .strip_prefix(['+', '\u{2212}'])
                .is_some_and(|digits| {
                    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
                }),
        }
    }
}

#[derive(Debug)]
struct Pattern(Vec<Piece>);

impl Pattern {
    fn parse(source: &str) -> Pattern {
        let mut pieces: Vec<Piece> = Vec::new();
        let mut rest = source;
        while !rest.is_empty() {
            match rest.find('{') {
                None => {
                    pieces.push(Piece::Text(rest.to_owned()));
                    break;
                }
                Some(open) => {
                    if open > 0 {
                        pieces.push(Piece::Text(rest[..open].to_owned()));
                    }
                    let close = rest[open..]
                        .find('}')
                        .map(|at| open + at)
                        .unwrap_or_else(|| panic!("an unclosed brace in {source:?}"));
                    let hole = match &rest[open + 1..close] {
                        "card" => Hole::Card,
                        "name" => Hole::Name,
                        "n" => Hole::N,
                        "power" => Hole::Power,
                        other => panic!("an unknown placeholder {{{other}}} in {source:?}"),
                    };
                    assert!(
                        !matches!(pieces.last(), Some(Piece::Hole(_))),
                        "two placeholders in a row in {source:?}"
                    );
                    pieces.push(Piece::Hole(hole));
                    rest = &rest[close + 1..];
                }
            }
        }
        Pattern(pieces)
    }

    fn holes(&self) -> Vec<Hole> {
        self.0
            .iter()
            .filter_map(|piece| match piece {
                Piece::Hole(hole) => Some(*hole),
                Piece::Text(_) => None,
            })
            .collect()
    }

    /// Every way `text` matches, each as the text its placeholders stand for.
    fn matches<'a>(&self, text: &'a str) -> Vec<Vec<Capture<'a>>> {
        let mut found = Vec::new();
        walk(&self.0, text, &mut Vec::new(), &mut found);
        found
    }
}

fn walk<'a>(
    pieces: &[Piece],
    text: &'a str,
    taken: &mut Vec<Capture<'a>>,
    found: &mut Vec<Vec<Capture<'a>>>,
) {
    match pieces {
        [] => {
            if text.is_empty() {
                found.push(taken.clone());
            }
        }
        [Piece::Text(literal), rest @ ..] => {
            if let Some(after) = text.strip_prefix(literal.as_str()) {
                walk(rest, after, taken, found);
            }
        }
        [Piece::Hole(hole), rest @ ..] => {
            // The hole takes text up to each place the next text of the pattern begins (or all
            // that is left, at the end of the pattern).
            let ends: Vec<usize> = match rest.first() {
                None => vec![text.len()],
                Some(Piece::Text(next)) => {
                    text.match_indices(next.as_str()).map(|(i, _)| i).collect()
                }
                Some(Piece::Hole(_)) => unreachable!("patterns don't have two holes in a row"),
            };
            for end in ends {
                let (text_of_hole, after) = text.split_at(end);
                if hole.fits(text_of_hole) {
                    taken.push((hole.name(), text_of_hole));
                    walk(rest, after, taken, found);
                    taken.pop();
                }
            }
        }
    }
}
