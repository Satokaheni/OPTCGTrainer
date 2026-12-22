//! The printed text of the cards, by card number: types, attributes, effect and trigger. A card
//! set of this version carries no text, so the deck builder reads it from
//! `data/card_text_1.46b.jsonl`, and from `data/card_text.jsonl` for the cards the first file
//! lacks. `data/card_text_checks.jsonl`, the cards as read in the official card list, comes before
//! both and always wins (Zach's order of sources: a ruling, then the printed card, then the sim).
//! The files are only read. Seven cards were copied from a web page with its leftovers and
//! without the attribute, which the page shows as a picture: `repair` fixes them as they are read.

use std::collections::HashMap;
use std::path::Path;

use optcg_cards::{CardDef, CardText};
use optcg_play::detail::CardDetail;

/// The printed text of the cards that have one.
#[derive(Clone, Debug, Default)]
pub struct Printed {
    by_id: HashMap<String, CardText>,
    /// The cards as the official card list prints them: they win over `by_id` and over a card
    /// list's own text.
    official: HashMap<String, CardText>,
}

impl Printed {
    /// The text of each line of `jsonl`, repaired, for the ids that aren't there yet. A line that
    /// isn't a card's text is skipped.
    pub fn add(&mut self, jsonl: &str) {
        for line in jsonl.lines() {
            if let Some((id, mut text)) = read_line(line) {
                repair(&id, &mut text);
                self.by_id.entry(id).or_insert(text);
            }
        }
    }

    /// The text of each line of the official card list's file, repaired. It wins over every other
    /// text, whenever it is added.
    pub fn add_official(&mut self, jsonl: &str) {
        for line in jsonl.lines() {
            if let Some((id, mut text)) = read_line(line) {
                repair(&id, &mut text);
                self.official.entry(id).or_insert(text);
            }
        }
    }

    /// The text files under `root/data/`: the official card list's first, then the newer file, then
    /// the older, so each only fills in the cards the ones before it lack. A missing file adds
    /// nothing.
    pub fn load(root: &Path) -> Printed {
        let mut printed = Printed::default();
        if let Ok(text) = std::fs::read_to_string(root.join("data").join("card_text_checks.jsonl")) {
            printed.add_official(&text);
        }
        for file in ["card_text_1.46b.jsonl", "card_text.jsonl"] {
            if let Ok(text) = std::fs::read_to_string(root.join("data").join(file)) {
                printed.add(&text);
            }
        }
        printed
    }

    /// What the official card list prints for the card, if it is in it.
    pub fn official(&self, id: &str) -> Option<&CardText> {
        self.official.get(id)
    }

    pub fn get(&self, id: &str) -> Option<&CardText> {
        self.official.get(id).or_else(|| self.by_id.get(id))
    }

    /// The card's printed text: the official card list's, else the card list's own (`own`, which
    /// the set `1.44a` carries), else the text files'.
    pub fn of<'a>(&'a self, id: &str, own: Option<&'a CardText>) -> Option<&'a CardText> {
        self.official.get(id).or(own).or_else(|| self.by_id.get(id))
    }

    pub fn len(&self) -> usize {
        self.by_id.len() + self.official.keys().filter(|id| !self.by_id.contains_key(*id)).count()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty() && self.official.is_empty()
    }
}

/// The words a card's reader shows: the official card list's replace what the detail has, and the
/// other texts only fill in what it lacks.
pub(crate) fn with_printed(detail: &mut CardDetail, def: &CardDef, printed: Option<&Printed>) {
    let official = printed.and_then(|p| p.official(&def.id));
    let Some(text) = official.or(def.text.as_ref()).or_else(|| printed.and_then(|p| p.get(&def.id))) else { return };
    if official.is_some() || detail.effect.is_empty() {
        detail.effect.clone_from(&text.effect);
    }
    if official.is_some() || detail.trigger.is_empty() {
        detail.trigger.clone_from(&text.trigger);
    }
    if official.is_some() || detail.types.is_empty() {
        detail.types.clone_from(&text.types);
    }
}

/// The cards whose attribute is a picture on the page the text came from. All seven are Slash.
const SLASH_PICTURE: [&str; 7] = ["OP03-032", "OP04-042", "OP06-026", "ST32-001", "ST32-003", "ST32-004", "ST32-005"];

/// Cuts what the web page left at the end of a text: "Switch to Card" and what follows it, and the
/// set's name before "CARD VIEW".
fn cut_leftovers(text: &str) -> &str {
    if let Some(at) = text.find(" Switch to Card") {
        return &text[..at];
    }
    if let Some(at) = text.find("CARD VIEW") {
        let before = &text[..at];
        let from = before.rfind(" STARTER DECK -").or_else(|| before.rfind(" -")).unwrap_or(before.len());
        return before[..from].trim_end();
    }
    text
}

/// Writes the attribute where the page showed a picture, as the other cards do: `<Slash> attribute`.
fn with_attribute(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(" attribute") {
        out.push_str(&rest[..at]);
        if !out.ends_with('>') {
            out.push_str(" <Slash>");
        }
        out.push_str(" attribute");
        rest = &rest[at + " attribute".len()..];
    }
    out + rest
}

fn repair(id: &str, text: &mut CardText) {
    for field in [&mut text.effect, &mut text.trigger] {
        if field.contains("Switch to Card") || field.contains("CARD VIEW") {
            *field = cut_leftovers(field).to_owned();
        }
        if SLASH_PICTURE.contains(&id) && field.contains(" attribute") {
            *field = with_attribute(field);
        }
    }
}

enum Value {
    Text(String),
    List(Vec<String>),
}

/// One line: a flat JSON object of strings and lists of strings, as the text files are written.
fn read_line(line: &str) -> Option<(String, CardText)> {
    let chars: Vec<char> = line.chars().collect();
    let mut r = Reader { chars: &chars, at: 0 };
    let mut fields: HashMap<String, Value> = HashMap::new();
    r.space();
    r.expect('{')?;
    loop {
        r.space();
        if r.peek()? == '}' {
            break;
        }
        let key = r.string()?;
        r.space();
        r.expect(':')?;
        r.space();
        let value = match r.peek()? {
            '"' => Value::Text(r.string()?),
            '[' => Value::List(r.list()?),
            'n' => {
                r.null()?;
                Value::Text(String::new())
            }
            _ => return None,
        };
        fields.insert(key, value);
        r.space();
        match r.peek()? {
            ',' => r.at += 1,
            '}' => break,
            _ => return None,
        }
    }
    let text = |key: &str| match fields.get(key) {
        Some(Value::Text(s)) => s.clone(),
        _ => String::new(),
    };
    let list = |key: &str| match fields.get(key) {
        Some(Value::List(l)) => l.clone(),
        _ => Vec::new(),
    };
    let id = text("id");
    (!id.is_empty()).then(|| {
        (
            id,
            CardText {
                name: text("name"),
                category: text("category"),
                types: list("types"),
                attribute: list("attribute"),
                effect: text("effect"),
                trigger: text("trigger"),
            },
        )
    })
}

struct Reader<'a> {
    chars: &'a [char],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn null(&mut self) -> Option<()> {
        "null".chars().try_for_each(|c| self.expect(c))
    }

    fn expect(&mut self, c: char) -> Option<()> {
        (self.peek()? == c).then(|| self.at += 1)
    }

    fn hex4(&mut self) -> Option<u32> {
        let digits: String = self.chars.get(self.at..self.at + 4)?.iter().collect();
        self.at += 4;
        u32::from_str_radix(&digits, 16).ok()
    }

    fn string(&mut self) -> Option<String> {
        self.expect('"')?;
        let mut out = String::new();
        loop {
            let c = self.peek()?;
            self.at += 1;
            match c {
                '"' => return Some(out),
                '\\' => {
                    let e = self.peek()?;
                    self.at += 1;
                    match e {
                        '"' | '\\' | '/' => out.push(e),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => {
                            let first = self.hex4()?;
                            let code = if (0xd800..0xdc00).contains(&first) {
                                self.expect('\\')?;
                                self.expect('u')?;
                                let second = self.hex4()?;
                                0x10000 + ((first - 0xd800) << 10) + second.checked_sub(0xdc00)?
                            } else {
                                first
                            };
                            out.push(char::from_u32(code)?);
                        }
                        _ => return None,
                    }
                }
                c => out.push(c),
            }
        }
    }

    fn list(&mut self) -> Option<Vec<String>> {
        self.expect('[')?;
        let mut out = Vec::new();
        loop {
            self.space();
            match self.peek()? {
                ']' => {
                    self.at += 1;
                    return Some(out);
                }
                ',' => self.at += 1,
                _ => out.push(self.string()?),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_file(name: &str) -> String {
        std::fs::read_to_string(optcg_cards::repo_path("data").join(name)).unwrap_or_default()
    }

    /// The other two files, as `load` read them before the official card list's came first.
    fn without_the_official() -> Printed {
        let mut printed = Printed::default();
        printed.add(&read_file("card_text_1.46b.jsonl"));
        printed.add(&read_file("card_text.jsonl"));
        printed
    }

    #[test]
    fn the_official_card_list_comes_first_and_wins_over_a_later_download() {
        let mut printed = Printed::default();
        printed.add("{\"id\": \"A-001\", \"effect\": \"download\"}\n");
        printed.add_official("{\"id\": \"A-001\", \"effect\": \"official\", \"power\": null, \"cost\": \"3\"}\n");
        printed.add("{\"id\": \"A-001\", \"effect\": \"a later download\"}\n");
        assert_eq!(printed.get("A-001").map(|t| t.effect.as_str()), Some("official"), "a null and a string in the line are fine");
        let own = CardText { effect: "the card list's own".to_owned(), ..CardText::default() };
        assert_eq!(printed.of("A-001", Some(&own)).map(|t| t.effect.as_str()), Some("official"));
        printed.add("{\"id\": \"A-002\", \"effect\": \"download\"}\n");
        assert_eq!(printed.of("A-002", Some(&own)).map(|t| t.effect.as_str()), Some("the card list's own"));
        assert_eq!(printed.of("A-002", None).map(|t| t.effect.as_str()), Some("download"));
        assert_eq!(printed.len(), 2);
        let root = std::env::temp_dir().join(format!("printed-official-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).expect("a folder");
        std::fs::write(root.join("data/card_text_1.46b.jsonl"), "{\"id\": \"B-001\", \"effect\": \"new\"}\n").expect("file");
        let missing = Printed::load(&root);
        assert_eq!(missing.get("B-001").map(|t| t.effect.as_str()), Some("new"), "a missing official file adds nothing");
        std::fs::write(root.join("data/card_text_checks.jsonl"), "{\"id\": \"B-001\", \"effect\": \"official\"}\n").expect("file");
        let both = Printed::load(&root);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(both.get("B-001").map(|t| t.effect.as_str()), Some("official"));
    }

    #[test]
    fn the_cards_the_official_list_corrected_or_the_other_files_lack_show_its_words() {
        let printed = Printed::load(&optcg_cards::repo_path(""));
        let text = |id: &str| printed.get(id).map(|t| t.effect.clone());
        assert!(text("OP09-058").is_some_and(|e| e.contains("Your opponent chooses")), "{:?}", text("OP09-058"));
        assert!(text("P-136").is_some_and(|e| e.contains("Give up to 1 rested DON!! card")), "a promo the other files lack");
        assert!(without_the_official().get("P-136").is_none());
        assert!(printed.get("ZZ-999").is_none(), "a card in none of the files shows none");
    }

    #[test]
    fn the_deck_builder_reads_the_official_attribute() {
        let db = optcg_cards::testing::set_db("1.46b");
        let (with, without) = (Printed::load(&optcg_cards::repo_path("")), without_the_official());
        let attributes = |printed: &Printed, id: &str| crate::deck_find::attributes_of(&crate::deck_find::Ctx::new(&db, printed), db.def(db.idx(id).expect(id)));
        for id in ["OP06-032", "OP06-004"] {
            assert_eq!(attributes(&with, id), ["Ranged"], "{id}");
            assert_ne!(attributes(&without, id), ["Ranged"], "{id}: the other files read it differently");
        }
    }

    #[test]
    fn only_the_cards_of_the_official_file_read_differently() {
        let (with, without) = (Printed::load(&optcg_cards::repo_path("")), without_the_official());
        let official: std::collections::BTreeSet<String> = read_file("card_text_checks.jsonl")
            .lines()
            .filter_map(|l| read_line(l).map(|(id, _)| id))
            .collect();
        assert!(official.len() >= 46, "{} cards in the official file", official.len());
        let mut changed = Vec::new();
        for id in with.official.keys().chain(without.by_id.keys()).collect::<std::collections::BTreeSet<_>>() {
            let (a, b) = (with.get(id), without.get(id));
            if a.map(|t| (&t.name, &t.types, &t.attribute, &t.effect, &t.trigger)) != b.map(|t| (&t.name, &t.types, &t.attribute, &t.effect, &t.trigger)) {
                changed.push(id.clone());
            }
        }
        assert!(changed.len() >= 20 + 7, "{changed:?}");
        assert!(changed.iter().all(|id| official.contains(id)), "a card outside the official file changed: {changed:?}");
    }

    #[test]
    fn a_line_is_read_with_its_escapes() {
        let mut printed = Printed::default();
        printed.add(
            "{\"id\": \"X-001\", \"name\": \"Q\\\"uote\", \"category\": \"LEADER\", \"types\": [\"Land of Wano\", \"Kid\"], \
\"attribute\": [], \"effect\": \"[Rush]\\n\\u2212 2000 \\ud83d\\ude00 \\\\\", \"trigger\": \"\"}\nnot json\n{\"id\": \"X-001\", \"name\": \"again\"}\n",
        );
        assert_eq!(printed.len(), 1, "a line that isn't a card's is skipped, and the first line of an id stays");
        let text = printed.get("X-001").expect("the card");
        assert_eq!(text.name, "Q\"uote");
        assert_eq!(text.types, ["Land of Wano", "Kid"]);
        assert_eq!(text.effect, "[Rush]\n\u{2212} 2000 \u{1f600} \\");
        assert!(printed.get("X-002").is_none());
    }

    fn files() -> [(&'static str, String); 2] {
        let root = optcg_cards::repo_path("data");
        ["card_text_1.46b.jsonl", "card_text.jsonl"]
            .map(|f| (f, std::fs::read_to_string(root.join(f)).unwrap_or_default()))
    }

    #[test]
    fn the_newer_file_comes_first_and_the_older_fills_in_what_it_lacks() {
        let mut printed = Printed::default();
        printed.add("{\"id\": \"A-001\", \"effect\": \"new\"}\n");
        printed.add("{\"id\": \"A-001\", \"effect\": \"old\"}\n{\"id\": \"A-002\", \"effect\": \"only old\"}\n");
        assert_eq!(printed.get("A-001").map(|t| t.effect.as_str()), Some("new"));
        assert_eq!(printed.get("A-002").map(|t| t.effect.as_str()), Some("only old"));
        let root = std::env::temp_dir().join(format!("printed-order-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).expect("a folder");
        std::fs::write(root.join("data/card_text_1.46b.jsonl"), "{\"id\": \"B-001\", \"effect\": \"new\"}\n").expect("file");
        std::fs::write(
            root.join("data/card_text.jsonl"),
            "{\"id\": \"B-001\", \"effect\": \"old\"}\n{\"id\": \"B-002\", \"effect\": \"only old\"}\n",
        )
        .expect("file");
        let loaded = Printed::load(&root);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(loaded.get("B-001").map(|t| t.effect.as_str()), Some("new"), "the new file wins");
        assert_eq!(loaded.get("B-002").map(|t| t.effect.as_str()), Some("only old"));
    }

    #[test]
    fn the_seven_broken_cards_read_whole_from_either_file() {
        let whole = [
            ("OP03-032", "This Character cannot be K.O.'d in battle by <Slash> attribute cards."),
            (
                "OP04-042",
                "[On Play] Up to 1 of your <Slash> attribute Characters gains +3000 power during this turn. Then, trash 1 card from the top of your deck.",
            ),
            (
                "OP06-026",
                "[On Play] Set up to 1 of your <Slash> attribute Characters with a cost of 4 or less as active. Then, you cannot attack a Leader during this turn.",
            ),
            (
                "ST32-001",
                "[On Play] You may rest your <Slash> attribute Leader or 1 of your DON!! cards: Draw 2 cards and trash 1 card from your hand.",
            ),
            (
                "ST32-003",
                "[Your Turn] When this Character becomes rested, draw 1 card and trash 1 card from your hand. [On Play] If your Leader has the <Slash> attribute, play up to 1 Character card with a cost of 5 or less that is either [Perona] or has the <Slash> attribute from your hand.",
            ),
            (
                "ST32-004",
                "If your Leader has the <Slash> attribute, this Character gains [Rush: Character]. (This card can attack Characters on the turn in which it is played.) [On Play] Rest up to 2 of your opponent's Characters with a cost of 2 or less.",
            ),
            (
                "ST32-005",
                "[Rush: Character] (This card can attack Characters on the turn in which it is played.) [On Play] If your Leader has the <Slash> attribute, rest up to 1 of your opponent's Characters with a cost of 2 or less.",
            ),
        ];
        for (file, text) in files() {
            let mut printed = Printed::default();
            printed.add(&text);
            for (id, effect) in whole {
                assert_eq!(printed.get(id).map(|t| t.effect.as_str()), Some(effect), "{id} from {file}");
            }
        }
    }

    #[test]
    fn no_text_keeps_the_pages_leftovers_or_a_missing_attribute() {
        for (file, text) in files() {
            let mut printed = Printed::default();
            printed.add(&text);
            for line in text.lines() {
                let Some((id, raw)) = read_line(line) else { continue };
                let read = printed.get(&id).expect("the card");
                for field in [&read.effect, &read.trigger] {
                    for leftover in ["CARD VIEW", "Switch to Card", "Product Information"] {
                        assert!(!field.contains(leftover), "{id} in {file} holds {leftover}");
                    }
                    for (at, _) in field.match_indices("attribute") {
                        assert!(field[..at].ends_with("> ") || field[..at].ends_with("\u{ff1e} "), "{id} in {file}: an attribute with no name: {field}");
                    }
                }
                if !SLASH_PICTURE.contains(&id.as_str()) {
                    assert_eq!((&read.effect, &read.trigger), (&raw.effect, &raw.trigger), "{id} in {file} is as it was");
                }
            }
        }
    }

    #[test]
    fn the_slash_cards_are_found_by_slash() {
        let mut printed = Printed::default();
        printed.add(&files()[0].1);
        for id in SLASH_PICTURE {
            let text = printed.get(id).expect("the card");
            assert!(format!("{} {}", text.effect, text.attribute.join(" ")).to_lowercase().contains("slash"), "{id}");
        }
    }

    #[test]
    fn the_real_files_read_the_same_as_a_json_reader_reads_them() {
        let root = optcg_cards::repo_path("");
        let printed = Printed::load(&root);
        let mut lines = 0;
        for file in ["card_text.jsonl", "card_text_1.46b.jsonl"] {
            let Ok(text) = std::fs::read_to_string(root.join("data").join(file)) else { continue };
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                lines += 1;
                let (id, read) = read_line(line).unwrap_or_else(|| panic!("a line of {file} is read: {line}"));
                assert!(!id.is_empty());
                assert!(printed.get(&id).is_some());
                assert!(read.effect.chars().all(|c| c != '\\'), "no escape is left in {id}");
            }
        }
        assert!(lines >= 2800 && printed.len() >= 2850, "{lines} lines, {} cards", printed.len());
    }
}
