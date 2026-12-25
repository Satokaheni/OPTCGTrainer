//! The words of the warning before an Event that would do nothing, against the print (the new-pages plan,
//! task 9b). `data/card_text_checks.jsonl`, the official card list, comes first and `data/card_text_1.46b.jsonl`
//! after it. A price is what stands before the colon of the [Main] or [Counter]; the warning says it as something
//! you can't do, in the card's own words.

use std::collections::HashMap;

use optcg_cards::repo_path;
use optcg_cards::testing::set_db;
use optcg_core::effects::EventNothing;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Action, Seat, ZoneKind};
use optcg_play::session::Session;
use optcg_play::warning::event_words;

const P0: Seat = Seat::P0;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";

/// The printed effect of each card: the official list's, else `card_text_1.46b.jsonl`'s.
fn printed() -> HashMap<String, String> {
    let mut out = HashMap::new();
    for file in ["card_text_checks.jsonl", "card_text_1.46b.jsonl"] {
        let text = std::fs::read_to_string(repo_path(&format!("data/{file}"))).expect("the text file");
        for line in text.lines() {
            let v: serde_json::Value = serde_json::from_str(line).expect("a line of json");
            if let (Some(id), Some(effect)) = (v["id"].as_str(), v["effect"].as_str()) {
                out.entry(id.to_owned()).or_insert_with(|| effect.to_owned());
            }
        }
    }
    out
}

/// What each listed Event says before it is played for nothing: its price as something you can't do. The
/// Events and their uses are the ones `crates/core/tests/event_warning.rs` sees warn.
const PRICES: &[(&str, bool, &str)] = &[
    ("EB01-051", false, "trash 2 cards from the top of your deck"),
    ("EB04-028", false, "trash 1 card from your hand"),
    ("EB04-049", false, "trash 2 cards from the top of your deck"),
    ("EB05-029", false, "trash 1 card from your hand"),
    ("EB05-040", false, "return 1 of your active DON!! cards to your DON!! deck"),
    ("EB05-049", false, "K.O. 1 of your {Thriller Bark Pirates} type Characters"),
    ("OP01-055", false, "rest 2 of your Characters"),
    ("OP11-098", false, "trash 3 cards from the top of your deck"),
    ("OP13-059", false, "return 1 of your Characters to the owner's hand"),
    ("OP15-077", false, "pay DON!! \u{2212}1"),
    ("OP16-020", false, "rest 1 of your DON!! cards and reveal 1 Character card with 8000 power from your hand"),
    ("OP16-117", false, "trash 1 card with a [Trigger] from your hand"),
    ("OP18-058", false, "return 1 of your Characters to the owner's hand"),
    ("OP18-059", false, "rest 1 of your DON!! cards and trash 1 card with a type including \"Baroque Works\" from your hand"),
    ("ST22-017", false, "reveal 2 cards with a type including \"Whitebeard Pirates\" from your hand"),
    ("EB05-049", true, "K.O. 1 of your {Thriller Bark Pirates} type Characters"),
    ("OP02-068", true, "trash 1 card from your hand"),
    ("OP03-097", true, "trash 1 card from your hand"),
    ("OP04-016", true, "trash 1 card from your hand"),
    ("OP05-037", true, "trash 1 card from your hand"),
    ("OP09-078", true, "pay DON!! \u{2212}2 and trash 1 card from your hand"),
    ("OP15-096", true, "trash 1 card from your hand"),
    ("OP16-020", true, "trash 1 card from your hand"),
    ("OP17-076", true, "trash 1 card from your hand"),
    ("OP18-059", true, "trash 1 card from your hand"),
];

const TAIL: &str = "You would still pay its cost and trash it. Play it anyway?";

#[test]
fn every_listed_event_says_its_price_in_its_own_words() {
    let (db, printed) = (set_db("1.46b"), printed());
    for &(id, counter, price) in PRICES {
        let name = &db.def(db.idx(id).expect("the card")).name;
        let effect = &printed[id];
        for why in [EventNothing::Price, EventNothing::NothingToPay] {
            let text = event_words(name, why, counter, effect);
            assert_eq!(text, format!("You can't {price}, so {name} would do nothing. {TAIL}"), "{id} counter {counter}");
        }
        let tag = if counter { "[Counter]" } else { "[Main]" };
        let at = effect.find(tag).expect("the tag is in its print");
        let colon = effect[at..].find(':').expect("a price ends at a colon") + at;
        let said = price.strip_prefix("pay ").unwrap_or(price).replace(" and trash", ", You may trash");
        assert!(effect[at..colon].contains(&said) || effect[at..colon].contains(price), "{id}: \"{price}\" is not in what stands before the colon: {}", &effect[at..colon]);
    }
}

/// OP08-053: "[Main] If your Leader's type includes "Whitebeard Pirates", look at 3 cards ...": no price, a condition.
#[test]
fn op08_053_says_its_condition_in_its_own_words() {
    let (db, printed) = (set_db("1.46b"), printed());
    let name = &db.def(db.idx("OP08-053").expect("the card")).name;
    let text = event_words(name, EventNothing::Condition, false, &printed["OP08-053"]);
    assert_eq!(
        text,
        format!("Its condition isn't met (if your Leader's type includes \"Whitebeard Pirates\"), so {name} would do nothing. {TAIL}")
    );
}

#[test]
fn a_reminder_in_parentheses_is_left_out_and_a_missing_part_says_less() {
    let with = "[Main] DON!! \u{2212}1 (You may return the given number of DON!! cards from your field to your DON!! deck.): Draw 1 card.";
    assert_eq!(
        event_words("X", EventNothing::Price, false, with),
        format!("You can't pay DON!! \u{2212}1, so X would do nothing. {TAIL}")
    );
    assert_eq!(
        event_words("X", EventNothing::Price, true, with),
        format!("You can't pay its price, so X would do nothing. {TAIL}"),
        "no [Counter] in the print"
    );
    assert_eq!(event_words("X", EventNothing::Condition, false, "[Main] Draw 1 card."), format!("Its condition isn't met, so X would do nothing. {TAIL}"));
}

#[test]
fn a_card_with_both_uses_is_read_by_the_one_played() {
    let both = "[Main] You may rest 2 of your Characters: Draw 2 cards. [Counter] You may trash 1 card from your hand: Up to 1 of your Leader gains +3000 power during this battle.";
    assert_eq!(event_words("X", EventNothing::Price, false, both), format!("You can't rest 2 of your Characters, so X would do nothing. {TAIL}"));
    assert_eq!(event_words("X", EventNothing::Price, true, both), format!("You can't trash 1 card from your hand, so X would do nothing. {TAIL}"));
}

fn session_with(event: &str, don: u8, others: usize) -> Session {
    let hand: Vec<&str> = std::iter::once(event).chain(std::iter::repeat_n(FILLER, others)).collect();
    let g = Scenario::new(set_db("1.46b"), [BUGGY, "OP17-039"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(Seat::P1, &[FILLER; 8])
        .don(P0, don, 0, 10 - don)
        .hand(P0, &hand)
        .build();
    Session::around(g, P0)
}

fn index_of(s: &Session, card: optcg_core::Uid) -> usize {
    s.options().iter().find(|o| matches!(o.action, Action::Activate { card: c, .. } if c == card)).expect("the Event is offered").index
}

#[test]
fn the_session_warns_for_my_event_option_only() {
    let s = session_with("OP15-077", 0, 2);
    let card = uid(s.game(), P0, ZoneKind::Hand, "OP15-077");
    let none = |_: &optcg_cards::CardDef| -> Option<String> { None };
    let warned = s.event_warning(s.serial(), index_of(&s, card), &none).expect("a price of DON!! −1 with none on the field");
    assert_eq!((warned.card, warned.counter, warned.why), (card, false, EventNothing::Price));
    assert!(warned.text.starts_with("You can't pay its price, so Lightning Dragon would do nothing."), "{}", warned.text);
    let printed = |def: &optcg_cards::CardDef| (def.id == "OP15-077").then(|| "[Main] DON!! \u{2212}1: Draw 1 card.".to_owned());
    assert!(s.event_warning(s.serial(), index_of(&s, card), &printed).expect("warns").text.starts_with("You can't pay DON!! \u{2212}1, so Lightning Dragon"));
    for o in s.options().iter().filter(|o| o.index != index_of(&s, card)) {
        assert_eq!(s.event_warning(s.serial(), o.index, &none), None, "{}", o.label);
    }
    assert_eq!(s.event_warning(s.serial() + 1, index_of(&s, card), &none), None, "a click for another decision");
    assert_eq!(s.event_warning(s.serial(), 999, &none), None, "no such option");
    let works = session_with("OP15-077", 1, 2);
    let card = uid(works.game(), P0, ZoneKind::Hand, "OP15-077");
    assert_eq!(works.event_warning(works.serial(), index_of(&works, card), &none), None, "with a DON!! to return it works");
}

#[test]
fn the_warning_doesnt_touch_the_game_or_its_file() {
    let s = session_with("EB01-051", 10, 0);
    let card = uid(s.game(), P0, ZoneKind::Hand, "EB01-051");
    let before = (s.serial(), format!("{:?}", s.game().decision()), s.log().len(), s.playtest().saved.choices.len());
    let none = |_: &optcg_cards::CardDef| -> Option<String> { None };
    for _ in 0..3 {
        let _ = s.event_warning(s.serial(), index_of(&s, card), &none);
    }
    assert_eq!(before, (s.serial(), format!("{:?}", s.game().decision()), s.log().len(), s.playtest().saved.choices.len()));
}

/// The uses the core spread sees warn (`crates/core/tests/event_warning.rs`, the same lists).
const LISTED_MAIN: &[&str] = &["EB01-051", "EB04-019", "EB04-028", "EB04-040", "EB04-049", "EB05-029", "EB05-039", "EB05-040", "EB05-049", "OP01-055", "OP06-017", "OP07-077", "OP08-053", "OP08-077", "OP08-097", "OP09-098", "OP10-019", "OP11-038", "OP11-098", "OP12-037", "OP12-038", "OP13-019", "OP13-040", "OP13-057", "OP13-058", "OP13-059", "OP14-037", "OP14-038", "OP14-059", "OP14-096", "OP15-077", "OP15-096", "OP16-020", "OP16-099", "OP16-115", "OP16-117", "OP17-036", "OP17-055", "OP17-056", "OP17-077", "OP18-057", "OP18-058", "OP18-059", "OP18-096", "ST11-003", "ST11-004", "ST22-015", "ST22-017", "ST37-016", "ST38-015", "ST38-016"];
const LISTED_COUNTER: &[&str] = &["EB01-028", "EB03-011", "EB05-049", "OP02-068", "OP03-097", "OP04-016", "OP05-037", "OP06-017", "OP08-115", "OP09-078", "OP11-115", "OP14-036", "OP14-078", "OP15-096", "OP16-020", "OP17-037", "OP17-076", "OP18-059"];

/// Every listed use, read against the print: a price phrase is a part of what stands before the colon of its [Main]
/// or [Counter] (what "pay DON!! −N" and the joined parts are made of is checked in the table above), and a
/// condition's clause is the card's own "If ..." up to its comma. Review I3: the six uses the first list lacked
/// (EB04-019, OP06-017 twice, OP14-036, OP14-037, OP14-038) are among them.
#[test]
fn every_listed_use_reads_as_its_print_does() {
    let (db, printed) = (set_db("1.46b"), printed());
    let mut checked = 0;
    for (list, counter) in [(LISTED_MAIN, false), (LISTED_COUNTER, true)] {
        for &id in list {
            let name = &db.def(db.idx(id).expect("the card")).name;
            let effect = &printed[id];
            let tag = if counter { "[Counter]" } else { "[Main]" };
            let from = effect.find(tag).unwrap_or_else(|| panic!("{id} has a {tag}"));
            let part = &effect[from..];
            for why in [EventNothing::Price, EventNothing::NothingToPay, EventNothing::Condition] {
                let text = event_words(name, why, counter, effect);
                assert!(text.ends_with(TAIL) && text.contains(&format!("so {name} would do nothing.")), "{id}: {text}");
                assert!(!text.contains("You can't if "), "{id}: {text}");
                if let Some(price) = text.strip_prefix("You can't ").filter(|p| !p.starts_with("pay its price")) {
                    let phrase = price.split(", so ").next().expect("a phrase");
                    let words: Vec<&str> = phrase.trim_start_matches("pay ").split(" and ").collect();
                    for w in words {
                        assert!(part.to_lowercase().contains(&w.to_lowercase()), "{id}: \"{w}\" is not in the print: {part}");
                    }
                }
                if let Some(rest) = text.strip_prefix("Its condition isn't met (if ") {
                    let clause = rest.split("), so ").next().expect("a clause");
                    assert!(part.contains(clause), "{id}: \"{clause}\" is not in the print: {part}");
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 200, "{checked} texts read");
    for id in ["EB04-019", "OP06-017", "OP14-036", "OP14-037", "OP14-038"] {
        assert!(LISTED_MAIN.contains(&id) || LISTED_COUNTER.contains(&id), "{id} is listed");
    }
}

/// Review I4. The AI is never warned: it holds Lightning Dragon, whose price (DON!! −1) it can't pay, and its pick
/// is the random pick over all its options as ever. With 40 hands of different sizes it plays the Event for nothing
/// (a mutant that steers it away from a warned Event never plays it).
#[test]
fn the_ai_plays_an_event_that_would_warn_like_any_other_option() {
    let mut played = 0;
    for k in 0..40usize {
        let mut hand = vec!["OP15-077"];
        hand.extend(std::iter::repeat_n(FILLER, k % 9));
        let g = Scenario::new(set_db("1.46b"), [BUGGY, "OP17-039"])
            .turn(4, Seat::P1)
            .deck(P0, &[FILLER; 8])
            .deck(Seat::P1, &[FILLER; 8])
            .don(Seat::P1, 0, 0, 10)
            .hand(Seat::P1, &hand)
            .build();
        let event = uid(&g, Seat::P1, ZoneKind::Hand, "OP15-077");
        assert!(g.event_warning(&Action::Activate { card: event, choice: 0 }).is_some(), "the AI's Event would warn");
        let options = g.decision().options.clone();
        let mut s = Session::around(g, P0);
        let at = options.iter().position(|o| *o == Action::Activate { card: event, choice: 0 }).expect("the AI is offered the Event");
        assert!(s.bot_move(), "the AI moves");
        let first = s.playtest().saved.choices[0] as usize;
        played += usize::from(first == at);
    }
    assert!(played > 0, "the AI never played the warned Event in 40 hands");
}
