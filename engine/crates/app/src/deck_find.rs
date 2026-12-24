//! What the deck builder's card list offers: the search, the filters, the order and the counts.
//! Nothing here draws, so the rules can be tested without a screen.

use std::cmp::Reverse;

use optcg_cards::{
    CardDb, CardDef, CardIdx, CardKind, CardText, Color as CardColor, DeckFormat, banned, fits_leader,
};

use crate::printed_text::Printed;

/// What the rules need to know about the cards: the card list, and the printed text of the cards
/// that have one (a card set of this version carries none of its own).
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub db: &'a CardDb,
    pub printed: &'a Printed,
}

impl<'a> Ctx<'a> {
    pub fn new(db: &'a CardDb, printed: &'a Printed) -> Ctx<'a> {
        Ctx { db, printed }
    }

    /// The card's printed text: the official card list's, else the card list's own, else the text
    /// files'.
    pub fn text<'b>(&'b self, def: &'b CardDef) -> Option<&'b CardText> {
        self.printed.of(&def.id, def.text.as_ref())
    }
}

/// A card of the set, not DON!! and not the empty entry the dump starts with.
pub fn is_card(def: &CardDef) -> bool {
    !def.id.is_empty() && def.id != "Don"
}

/// Whether the engine can play the card: no setting it can't run, and its effects on the tested
/// list. A card that isn't this is one `check_deck` would refuse.
pub fn works(def: &CardDef) -> bool {
    def.unsupported.is_empty() && (def.actions.is_empty() || def.tested)
}

/// `s` as lower case letters and digits only, so a search ignores case, dots, dashes and spaces.
pub fn plain(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// `1234` as `1,234`.
pub fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub const COLORS: [CardColor; 6] =
    [CardColor::Red, CardColor::Green, CardColor::Blue, CardColor::Purple, CardColor::Black, CardColor::Yellow];

pub fn color_word(c: CardColor) -> &'static str {
    match c {
        CardColor::Red => "Red",
        CardColor::Green => "Green",
        CardColor::Blue => "Blue",
        CardColor::Purple => "Purple",
        CardColor::Black => "Black",
        CardColor::Yellow => "Yellow",
    }
}

pub fn kind_word(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Leader => "Leader",
        CardKind::Character => "Character",
        CardKind::Event => "Event",
        CardKind::Stage => "Stage",
    }
}

/// `EastBlue` as `East Blue`.
fn spaced(name: &str) -> String {
    let mut out = String::new();
    let mut before: Option<char> = None;
    for c in name.chars() {
        if c.is_uppercase() && before.is_some_and(|b| b.is_lowercase() || b.is_ascii_digit()) {
            out.push(' ');
        }
        out.push(c);
        before = Some(c);
    }
    out
}

/// The types of a card (`East Blue`, `Straw Hat Crew`) as its set prints them, and the set's own
/// name for each category the card has that the print doesn't give.
pub fn types_of(ctx: &Ctx, def: &CardDef) -> Vec<String> {
    let mut names: Vec<String> = ctx.text(def).map(|t| t.types.clone()).unwrap_or_default();
    for category in &def.categories {
        if let Some(name) = ctx.db.rules().categories.get(category) {
            let name = spaced(name);
            if !names.iter().any(|known| plain(known) == plain(&name)) {
                names.push(name);
            }
        }
    }
    names
}

/// The five attributes a card may have.
pub const ATTRIBUTES: [&str; 5] = ["Slash", "Strike", "Ranged", "Special", "Wisdom"];

/// The card's attributes: as printed, else by the card list's own numbers.
pub fn attributes_of(ctx: &Ctx, def: &CardDef) -> Vec<&'static str> {
    let printed: Vec<&'static str> = ctx
        .text(def)
        .into_iter()
        .flat_map(|t| t.attribute.iter())
        .filter_map(|a| ATTRIBUTES.iter().copied().find(|known| known.eq_ignore_ascii_case(a)))
        .collect();
    if !printed.is_empty() {
        return printed;
    }
    def.attributes.iter().filter_map(|&code| ATTRIBUTE_CODES.get(usize::from(code)).copied().flatten()).collect()
}

/// The card list's attribute numbers: its `strikeType`.
const ATTRIBUTE_CODES: [Option<&str>; 6] = [None, Some("Slash"), Some("Strike"), Some("Ranged"), Some("Special"), Some("Wisdom")];

/// The sim's block for cards that have none of their own; it is never shown as a number.
pub const BLOCK_X: u16 = 999;

/// The card's block: its own when above 0, else its set's.
pub fn block_of(def: &CardDef, db: &CardDb) -> u16 {
    if def.block_override > 0 { def.block_override } else { db.rules().blocks.get(set_of(&def.id)).copied().unwrap_or(0) }
}

/// A block as the person reads it: 1 to 5, and `X` for the sim's 999.
pub fn block_label(block: u16) -> String {
    if block == BLOCK_X { "X".to_owned() } else { block.to_string() }
}

/// The blocks the filter offers.
pub const BLOCKS: [u16; 6] = [1, 2, 3, 4, 5, BLOCK_X];

/// Words of a card's effect a person filters by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyword {
    Blocker,
    Rush,
    RushCharacter,
    DoubleAttack,
    Banish,
    Unblockable,
    Trigger,
    OnPlay,
    WhenAttacking,
    ActivateMain,
    OnKo,
    OnBlock,
    OncePerTurn,
    YourTurn,
    OpponentsTurn,
    EndOfYourTurn,
    Counter,
    OnOpponentsAttack,
    Main,
    DonX,
}

impl Keyword {
    pub const ALL: [Keyword; 20] = [
        Keyword::Blocker,
        Keyword::Rush,
        Keyword::RushCharacter,
        Keyword::DoubleAttack,
        Keyword::Banish,
        Keyword::Unblockable,
        Keyword::Trigger,
        Keyword::OnPlay,
        Keyword::WhenAttacking,
        Keyword::ActivateMain,
        Keyword::OnKo,
        Keyword::OnBlock,
        Keyword::OncePerTurn,
        Keyword::YourTurn,
        Keyword::OpponentsTurn,
        Keyword::EndOfYourTurn,
        Keyword::Counter,
        Keyword::OnOpponentsAttack,
        Keyword::Main,
        Keyword::DonX,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Keyword::Blocker => "Blocker",
            Keyword::Rush => "Rush",
            Keyword::RushCharacter => "Rush: Character",
            Keyword::DoubleAttack => "Double Attack",
            Keyword::Banish => "Banish",
            Keyword::Unblockable => "Unblockable",
            Keyword::Trigger => "Trigger",
            Keyword::OnPlay => "On Play",
            Keyword::WhenAttacking => "When Attacking",
            Keyword::ActivateMain => "Activate: Main",
            Keyword::OnKo => "On K.O.",
            Keyword::OnBlock => "On Block",
            Keyword::OncePerTurn => "Once Per Turn",
            Keyword::YourTurn => "Your Turn",
            Keyword::OpponentsTurn => "Opponent's Turn",
            Keyword::EndOfYourTurn => "End of Your Turn",
            Keyword::Counter => "Counter",
            Keyword::OnOpponentsAttack => "On Your Opponent's Attack",
            Keyword::Main => "Main",
            Keyword::DonX => "DON!! x",
        }
    }

    /// How the card's printed text writes it, in brackets. `DON!! x` is the start of `[DON!! x1]`.
    fn printed(self) -> &'static str {
        match self {
            Keyword::DonX => "[DON!! x",
            other => other.bracket(),
        }
    }

    fn bracket(self) -> &'static str {
        match self {
            Keyword::Blocker => "[Blocker]",
            Keyword::Rush => "[Rush]",
            Keyword::RushCharacter => "[Rush: Character]",
            Keyword::DoubleAttack => "[Double Attack]",
            Keyword::Banish => "[Banish]",
            Keyword::Unblockable => "[Unblockable]",
            Keyword::Trigger => "[Trigger]",
            Keyword::OnPlay => "[On Play]",
            Keyword::WhenAttacking => "[When Attacking]",
            Keyword::ActivateMain => "[Activate: Main]",
            Keyword::OnKo => "[On K.O.]",
            Keyword::OnBlock => "[On Block]",
            Keyword::OncePerTurn => "[Once Per Turn]",
            Keyword::YourTurn => "[Your Turn]",
            Keyword::OpponentsTurn => "[Opponent's Turn]",
            Keyword::EndOfYourTurn => "[End of Your Turn]",
            Keyword::Counter => "[Counter]",
            Keyword::OnOpponentsAttack => "[On Your Opponent's Attack]",
            Keyword::Main => "[Main]",
            Keyword::DonX => "[DON!! x1]",
        }
    }

    /// What the card list's own data says: `None` where the data has nothing for it.
    pub fn in_data(self, def: &CardDef) -> Option<bool> {
        let any_proc = |f: fn(&optcg_cards::v3::Proc) -> bool| def.actions.iter().any(|a| f(&a.proc));
        let any_effect = |f: fn(&optcg_cards::v3::Effect) -> bool| {
            def.actions.iter().flat_map(|a| &a.steps).any(|s| f(&s.effect))
        };
        Some(match self {
            Keyword::Blocker => any_effect(|e| e.blocker),
            Keyword::Rush => return None,
            Keyword::RushCharacter => any_effect(|e| e.rush_characters),
            Keyword::DoubleAttack => any_effect(|e| e.gain_double_attack || e.double_attack),
            Keyword::Banish => any_effect(|e| e.gain_banish),
            Keyword::Unblockable => any_effect(|e| e.gain_unblockable || e.unblockable),
            Keyword::Trigger => any_proc(|p| p.trigger),
            Keyword::OnPlay => any_proc(|p| p.on_play),
            Keyword::WhenAttacking => any_proc(|p| p.on_attack),
            Keyword::ActivateMain => def.kind != CardKind::Event && any_proc(|p| p.activate_main),
            Keyword::OnKo => any_proc(|p| p.on_ko),
            Keyword::OnBlock | Keyword::EndOfYourTurn | Keyword::DonX => return None,
            Keyword::OncePerTurn => any_proc(|p| p.once_per_turn),
            Keyword::YourTurn => any_proc(|p| p.your_turn),
            Keyword::OpponentsTurn => any_proc(|p| p.opponent_turn),
            Keyword::Counter => def.kind == CardKind::Event && any_proc(|p| p.counter),
            Keyword::OnOpponentsAttack => any_proc(|p| p.on_opponent_attack),
            Keyword::Main => def.kind == CardKind::Event && any_proc(|p| p.activate_main),
        })
    }

    /// Whether the card's printed text carries it. A card with no printed text says nothing.
    pub fn in_print(self, ctx: &Ctx, def: &CardDef) -> bool {
        let Some(text) = ctx.text(def) else { return false };
        self == Keyword::Trigger && !text.trigger.trim().is_empty() || text.effect.contains(self.printed())
    }

    /// Whether the card has it: its data says so, or its printed text does.
    pub fn has(self, ctx: &Ctx, def: &CardDef) -> bool {
        self.in_data(def).unwrap_or(false) || self.in_print(ctx, def)
    }
}

/// How cards are put in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    /// The main sets first, newest first, then the rest.
    #[default]
    Newest,
    /// Cheapest first.
    Cost,
    /// Strongest first.
    Power,
    /// A to Z.
    Name,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Newest, Sort::Cost, Sort::Power, Sort::Name];

    pub fn label(self) -> &'static str {
        match self {
            Sort::Newest => "Newest set",
            Sort::Cost => "Cost, low to high",
            Sort::Power => "Power, high to low",
            Sort::Name => "Name, A to Z",
        }
    }
}

/// The filter buttons. Inside one, any choice may match. Between them, all must.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Color,
    Type,
    Cost,
    Counter,
    Keyword,
    Archetype,
    Set,
    Power,
    More,
}

impl Group {
    pub const ALL: [Group; 9] = [
        Group::Color,
        Group::Type,
        Group::Cost,
        Group::Counter,
        Group::Keyword,
        Group::Archetype,
        Group::Set,
        Group::Power,
        Group::More,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Group::Color => "Color",
            Group::Type => "Type",
            Group::Cost => "Cost",
            Group::Counter => "Counter",
            Group::Keyword => "Keyword",
            Group::Archetype => "Archetype",
            Group::Set => "Set",
            Group::Power => "Power",
            Group::More => "More",
        }
    }
}

/// The powers a card has, in thousands, for the Power button.
pub const POWERS: [i32; 14] = [0, 1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000, 9000, 10000, 11000, 12000, 13000];

/// The counters a card has.
pub const COUNTERS: [i32; 3] = [0, 1000, 2000];

/// Puts `x` in the list, or takes it out when it is there.
pub fn flip<T: PartialEq>(list: &mut Vec<T>, x: T) {
    match list.iter().position(|known| *known == x) {
        Some(at) => {
            list.remove(at);
        }
        None => list.push(x),
    }
}

/// What the search box and the filter buttons ask of the card list. An empty list is no filter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filters {
    /// Words that must all match, in any order. See `Filters::keeps`.
    pub text: String,
    pub colors: Vec<CardColor>,
    pub kinds: Vec<CardKind>,
    /// Costs, where 10 is 10 or more.
    pub costs: Vec<i8>,
    pub counters: Vec<i32>,
    pub keywords: Vec<Keyword>,
    /// Types such as `East Blue`.
    pub archetypes: Vec<String>,
    /// Sets' names, such as `OP09`.
    pub sets: Vec<String>,
    pub powers: Vec<i32>,
    pub attributes: Vec<String>,
    pub blocks: Vec<u16>,
    /// "Works already": only cards the engine can play.
    pub working_only: bool,
    /// Standard hides the cards it bans, unless this is on.
    pub show_banned: bool,
    pub sort: Sort,
}

/// One word of a text, or of a search: as written (lower case, with the brackets and marks around it
/// cut off but the dots in it kept), and as `plain` letters and digits.
struct Word {
    raw: String,
    plain: String,
}

fn word_of(w: &str) -> Word {
    let raw: String = w.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric() && c != '.').to_owned();
    let raw = raw.trim_start_matches('.').to_owned();
    Word { plain: plain(&raw), raw }
}

/// The words of a text, split at spaces. A word with no letter or digit is no word.
fn words_of(text: &str) -> Vec<Word> {
    text.split_whitespace().map(word_of).filter(|w| !w.plain.is_empty()).collect()
}

/// The words of a search. A word with none is no word.
fn terms(text: &str) -> Vec<Word> {
    words_of(text)
}

/// What a card answers to in a search.
struct Haystack {
    /// The name and the other names, whole, as `plain` writes them.
    names: Vec<String>,
    /// The card number as `plain` writes it, and the part after the dash.
    id: String,
    number: String,
    /// The words of the names, types, colors, kind, keywords and printed text.
    words: Vec<Word>,
    /// The words of the types alone, as `plain` writes them: a number is looked for there too.
    types: Vec<String>,
}

fn haystack(ctx: &Ctx, def: &CardDef) -> Haystack {
    let mut names = vec![plain(&def.name)];
    names.extend(def.extra_names.iter().map(|n| plain(n)));
    let mut text: Vec<String> = vec![def.name.clone()];
    text.extend(def.extra_names.iter().cloned());
    text.extend(types_of(ctx, def));
    text.extend(def.colors.iter().map(|c| color_word(*c).to_owned()));
    text.push(kind_word(def.kind).to_owned());
    text.extend(Keyword::ALL.iter().filter(|k| k.has(ctx, def)).map(|k| k.label().to_owned()));
    if let Some(printed) = ctx.text(def) {
        text.push(printed.effect.clone());
        text.push(printed.trigger.clone());
    }
    Haystack {
        names,
        id: plain(&def.id),
        number: plain(def.id.split_once('-').map_or("", |(_, n)| n)),
        words: text.iter().flat_map(|t| words_of(t)).collect(),
        types: types_of(ctx, def).iter().flat_map(|t| words_of(t)).map(|w| w.plain).collect(),
    }
}

/// Whether one word of a search is in the card. A word is looked for at the start of the card's
/// words: `K.O.` is a word of its own, and finds only what has `K.O.`, and `kuz` finds Kuzan. A
/// number is the card's cost, power or counter as written (`4`, `5000`), or the start of the card's
/// number when it has two digits or more (`08` for `080` to `089`), or a whole word of a type (the
/// `66` of `GERMA 66`). A card number is looked for anywhere in it.
fn word_matches(word: &Word, def: &CardDef, hay: &Haystack) -> bool {
    let word_plain = &word.plain;
    if word_plain.chars().all(|c| c.is_ascii_digit()) {
        let as_number = word_plain.parse::<i32>().ok().filter(|n| n.to_string() == *word_plain);
        let by_value = as_number.is_some_and(|n| i32::from(def.cost) == n || def.power == n || def.counter == n);
        return by_value
            || hay.types.contains(word_plain)
            || (word_plain.len() >= 2 && (hay.number.starts_with(word_plain.as_str()) || hay.names.iter().any(|f| f.contains(word_plain.as_str()))));
    }
    let dotted = word.raw.chars().any(|c| !c.is_alphanumeric());
    hay.id.contains(word_plain.as_str())
        || hay.words.iter().any(|w| if dotted { w.raw.starts_with(&word.raw) } else { w.plain.starts_with(word_plain.as_str()) })
}

impl Filters {
    /// The filters a Leader's list starts with: its colors, and the kinds a deck holds besides it.
    /// With no Leader, the Leaders.
    pub fn base(leader: Option<&CardDef>) -> Filters {
        match leader {
            Some(l) => Filters {
                colors: l.colors.clone(),
                kinds: vec![CardKind::Character, CardKind::Event, CardKind::Stage],
                ..Filters::default()
            },
            None => Filters { kinds: vec![CardKind::Leader], ..Filters::default() },
        }
    }

    /// How many choices are on in a button.
    pub fn on(&self, group: Group) -> usize {
        match group {
            Group::Color => self.colors.len(),
            Group::Type => self.kinds.len(),
            Group::Cost => self.costs.len(),
            Group::Counter => self.counters.len(),
            Group::Keyword => self.keywords.len(),
            Group::Archetype => self.archetypes.len(),
            Group::Set => self.sets.len(),
            Group::Power => self.powers.len(),
            Group::More => {
                self.attributes.len() + self.blocks.len() + usize::from(self.working_only) + usize::from(self.show_banned)
            }
        }
    }

    /// How many choices the person made beyond `base`: the number on Clear.
    pub fn user_set(&self, base: &Filters) -> usize {
        let apart = |a: &[CardColor], b: &[CardColor]| a.iter().filter(|x| !b.contains(x)).count() + b.iter().filter(|x| !a.contains(x)).count();
        let kinds = self.kinds.iter().filter(|x| !base.kinds.contains(x)).count()
            + base.kinds.iter().filter(|x| !self.kinds.contains(x)).count();
        apart(&self.colors, &base.colors)
            + kinds
            + [Group::Cost, Group::Counter, Group::Keyword, Group::Archetype, Group::Set, Group::Power, Group::More]
                .iter()
                .map(|g| self.on(*g))
                .sum::<usize>()
            + usize::from(!self.text.trim().is_empty())
    }

    /// `base` again, with the order the person chose.
    pub fn cleared(&self, base: &Filters) -> Filters {
        Filters { sort: self.sort, ..base.clone() }
    }

    /// Whether the card passes the filters. Each word of the text must be found, in any order: in
    /// the name, another name, the card number, a type, a color, the kind (`Event`), a keyword or
    /// the printed text. Case, dots, dashes and spaces don't matter.
    pub fn keeps(&self, ctx: &Ctx, def: &CardDef) -> bool {
        self.keeps_with(ctx, def, &terms(&self.text))
    }

    fn keeps_with(&self, ctx: &Ctx, def: &CardDef, words: &[Word]) -> bool {
        let lazy = |empty: bool, f: &dyn Fn() -> bool| empty || f();
        lazy(self.colors.is_empty(), &|| self.colors.iter().any(|c| def.colors.contains(c)))
            && lazy(self.kinds.is_empty(), &|| self.kinds.contains(&def.kind))
            && lazy(self.costs.is_empty(), &|| self.costs.contains(&def.cost.clamp(0, 10)))
            && lazy(self.counters.is_empty(), &|| self.counters.contains(&def.counter))
            && lazy(self.powers.is_empty(), &|| self.powers.contains(&def.power))
            && lazy(self.sets.is_empty(), &|| self.sets.iter().any(|s| s == set_of(&def.id)))
            && lazy(self.blocks.is_empty(), &|| self.blocks.contains(&block_of(def, ctx.db)))
            && (!self.working_only || works(def))
            && lazy(self.keywords.is_empty(), &|| self.keywords.iter().any(|k| k.has(ctx, def)))
            && lazy(self.attributes.is_empty(), &|| {
                let have = attributes_of(ctx, def);
                self.attributes.iter().any(|a| have.iter().any(|h| h.eq_ignore_ascii_case(a)))
            })
            && lazy(self.archetypes.is_empty(), &|| {
                let have: Vec<String> = types_of(ctx, def).iter().map(|t| plain(t)).collect();
                self.archetypes.iter().any(|a| have.contains(&plain(a)))
            })
            && lazy(words.is_empty(), &|| {
                let hay = haystack(ctx, def);
                words.iter().all(|w| word_matches(w, def, &hay))
            })
    }
}

/// `OP09` for `OP09-001`, `P` for `P-001`.
pub fn set_of(id: &str) -> &str {
    id.split('-').next().unwrap_or(id)
}

/// A set's place in the list: the main sets first, newest first, then the rest.
fn order(id: &str) -> (u8, Reverse<u32>, String) {
    let set = set_of(id);
    let letters: String = set.chars().take_while(char::is_ascii_alphabetic).collect();
    let digits: u32 = set.chars().skip_while(char::is_ascii_alphabetic).collect::<String>().parse().unwrap_or(0);
    let rank = match letters.as_str() {
        "OP" => 0,
        "EB" => 1,
        "PRB" => 2,
        "ST" => 3,
        _ => 4,
    };
    (rank, Reverse(digits), id.to_owned())
}

/// What the card list shows, and how many cards work.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    pub shown: Vec<CardIdx>,
    /// Real cards in the set, and how many of them work.
    pub total: usize,
    pub works_all: usize,
    /// The cards the list may hold before the filters (every Leader without one; the cards the
    /// Leader can use with one; the cards Standard bans only with `show_banned`), and how many of
    /// them work.
    pub fit: usize,
    pub fit_works: usize,
    /// The types and the sets of those cards, for the Archetype and Set buttons.
    pub types: Vec<String>,
    pub sets: Vec<String>,
}

/// The cards to offer: the Leaders, working ones first, while there is no Leader, and else the
/// cards this Leader can use in this format, whatever the filters say. Standard leaves out the
/// cards it bans unless `filters.show_banned`. `filters` narrow either, and put the cards in order.
pub fn catalog(ctx: &Ctx, leader: Option<CardIdx>, format: DeckFormat, filters: &Filters) -> Catalog {
    let db = ctx.db;
    let leader_def = leader.map(|l| db.def(l));
    let words = terms(&filters.text);
    let mut found = Catalog::default();
    let mut shown: Vec<CardIdx> = Vec::new();
    let mut types: Vec<(String, String)> = Vec::new();
    let mut sets: Vec<String> = Vec::new();
    for i in 0..db.len() {
        let idx = CardIdx(u16::try_from(i).expect("few cards"));
        let def = db.def(idx);
        if !is_card(def) {
            continue;
        }
        found.total += 1;
        found.works_all += usize::from(works(def));
        if !filters.show_banned && banned(def, format, db) {
            continue;
        }
        let usable = match leader_def {
            Some(l) => fits_leader(l, def, format, db),
            None => def.kind == CardKind::Leader,
        };
        if !usable {
            continue;
        }
        found.fit += 1;
        found.fit_works += usize::from(works(def));
        for t in types_of(ctx, def) {
            if !types.iter().any(|(key, _)| *key == plain(&t)) {
                types.push((plain(&t), t));
            }
        }
        if !sets.iter().any(|s| s == set_of(&def.id)) {
            sets.push(set_of(&def.id).to_owned());
        }
        if filters.keeps_with(ctx, def, &words) {
            shown.push(idx);
        }
    }
    let sort = filters.sort;
    shown.sort_by_cached_key(|&i| {
        let def = db.def(i);
        let (first, second) = match sort {
            Sort::Newest => (0, String::new()),
            Sort::Cost => (i64::from(def.cost), String::new()),
            Sort::Power => (-i64::from(def.power), String::new()),
            Sort::Name => (0, plain(&def.name)),
        };
        (leader_def.is_none() && !works(def), first, second, order(&def.id))
    });
    types.sort();
    sets.sort_by_key(|s| order(&format!("{s}-")));
    found.types = types.into_iter().map(|(_, name)| name).collect();
    found.sets = sets;
    found.shown = shown;
    found
}

/// Why a Leader's list is short, when its own rules refuse cards of its colors: `only East Blue
/// cards`, `no cards that cost 5 or more`, `no Events that cost 2 or more`, else that it has a
/// limit of its own. `None` for a Leader that refuses nothing, and in Unlimited.
pub fn leader_limit(ctx: &Ctx, leader: &CardDef, format: DeckFormat) -> Option<String> {
    if format != DeckFormat::Standard || !ctx.db.rules().leader_refuses.contains_key(&leader.id) {
        return None;
    }
    let db = ctx.db;
    let in_colors: Vec<&CardDef> = (0..db.len())
        .map(|i| db.def(CardIdx(i as u16)))
        .filter(|d| is_card(d) && d.kind != CardKind::Leader && d.colors.first().is_some_and(|c| leader.colors.contains(c)))
        .collect();
    let (allowed, refused): (Vec<&CardDef>, Vec<&CardDef>) =
        in_colors.iter().copied().partition(|d| fits_leader(leader, d, format, db));
    if refused.is_empty() {
        return None;
    }
    if let Some(first) = allowed.first() {
        let mut common: Vec<String> = types_of(ctx, first);
        for def in &allowed[1..] {
            let have: Vec<String> = types_of(ctx, def).iter().map(|t| plain(t)).collect();
            common.retain(|t| have.contains(&plain(t)));
        }
        let held = |t: &String| in_colors.iter().filter(|d| types_of(ctx, d).iter().any(|x| plain(x) == plain(t))).count();
        if let Some(best) = common.iter().min_by_key(|t| held(t)) {
            return Some(format!("only {best} cards"));
        }
    }
    let dearest = refused.iter().map(|d| i32::from(d.cost)).min().unwrap_or(0);
    let costly = |d: &&CardDef| i32::from(d.cost) >= dearest;
    if in_colors.iter().copied().filter(costly).count() == refused.len() && refused.iter().all(costly) {
        return Some(format!("no cards that cost {dearest} or more"));
    }
    let dearest_event = refused.iter().filter(|d| d.kind == CardKind::Event).map(|d| i32::from(d.cost)).min();
    if let Some(from) = dearest_event {
        let events = |d: &&CardDef| d.kind == CardKind::Event && i32::from(d.cost) >= from;
        if in_colors.iter().copied().filter(events).count() == refused.len() && refused.iter().all(events) {
            return Some(format!("no Events that cost {from} or more"));
        }
    }
    Some("This Leader has a limit of its own".to_owned())
}

/// The line above the search box: the Leader, what its colors allow and, when its own rules cut
/// the list short, why.
pub fn leader_line(ctx: &Ctx, leader: Option<CardIdx>, format: DeckFormat) -> String {
    let Some(leader) = leader.map(|l| ctx.db.def(l)) else {
        return "No Leader yet: the list shows Leaders only. Click one to start your deck.".to_owned();
    };
    let colors: Vec<String> = leader.colors.iter().map(|c| color_word(*c).to_lowercase()).collect();
    let colors = colors.join(" or ");
    let name = &leader.name;
    match leader_limit(ctx, leader, format) {
        Some(limit) if limit.starts_with("only ") => {
            format!("Leader: {name}, only {colors} {}", limit.trim_start_matches("only "))
        }
        Some(limit) if limit.starts_with("no cards that cost ") => {
            let from: i32 = limit.split_whitespace().nth(4).and_then(|n| n.parse().ok()).unwrap_or(1);
            format!("Leader: {name}, only {colors} cards that cost {} or less", from - 1)
        }
        Some(limit) if limit.starts_with("This Leader") => {
            format!("Leader: {name}, {colors} cards only. {limit}")
        }
        Some(limit) => format!("Leader: {name}, {colors} cards, but {limit}"),
        None => format!("Leader: {name}, {colors} cards only"),
    }
}

/// What the list says when nothing is shown: what was searched, in words, so the person can see
/// whether a word or a filter is the cause.
pub fn empty_note(filters: &Filters, base: &Filters) -> String {
    let text = filters.text.trim();
    let others = Filters { text: String::new(), ..filters.clone() }.user_set(base) > 0;
    match (text.is_empty(), others) {
        (false, false) => format!("No card matches \"{text}\". Searched names, other names, numbers, types and effects."),
        (false, true) => format!(
            "No card matches \"{text}\" with these filters. Searched names, other names, numbers, types and effects."
        ),
        (true, true) => "No card matches these filters. Take one off, or click Clear.".to_owned(),
        (true, false) => "There are no cards to show.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use optcg_cards::testing::set_db;

    use super::*;

    fn db() -> Arc<CardDb> {
        set_db("1.45b")
    }

    fn printed() -> &'static Printed {
        static PRINTED: OnceLock<Printed> = OnceLock::new();
        PRINTED.get_or_init(|| Printed::load(&optcg_cards::repo_path("")))
    }

    fn real(db: &CardDb) -> Vec<&CardDef> {
        (0..db.len()).map(|i| db.def(CardIdx(i as u16))).filter(|d| is_card(d)).collect()
    }

    fn found(db: &CardDb, text: &str) -> Vec<String> {
        let ctx = Ctx::new(db, printed());
        let f = Filters { text: text.to_owned(), ..Filters::default() };
        real(db).into_iter().filter(|d| f.keeps(&ctx, d)).map(|d| d.id.clone()).collect()
    }

    fn shown(db: &CardDb, leader: &str, filters: &Filters) -> Vec<CardIdx> {
        catalog(&Ctx::new(db, printed()), db.idx(leader), DeckFormat::Standard, filters).shown
    }

    #[test]
    fn a_search_finds_the_name_other_names_number_and_type() {
        let db = db();
        let teach = db.def(db.idx("OP09-081").expect("Teach"));
        assert!(found(&db, "BlackBeard").contains(&teach.id), "a type, in any case");
        assert!(found(&db, &teach.name.to_uppercase()).contains(&teach.id), "the name");
        for text in ["op09-08", "OP09 08", "op0908", "Op09.08"] {
            let ids = found(&db, text);
            assert!(ids.contains(&"OP09-081".to_owned()), "{text}");
            assert!(ids.iter().all(|id| id.starts_with("OP09-08")), "{text}: {ids:?}");
        }
        let other = real(&db).into_iter().find(|d| !d.extra_names.is_empty()).expect("a card with another name");
        assert!(found(&db, &other.extra_names[0]).contains(&other.id), "another name of {}", other.name);
        assert_eq!(found(&db, "zzzzzz"), Vec::<String>::new());
        assert_eq!(found(&db, "  ").len(), real(&db).len(), "no words, no filter");
    }

    #[test]
    fn a_type_with_a_number_in_its_name_is_found() {
        let db = db();
        let ctx = Ctx::new(&db, printed());
        let germa: Vec<String> = real(&db).into_iter().filter(|d| types_of(&ctx, d).iter().any(|t| t.eq_ignore_ascii_case("GERMA 66"))).map(|d| d.id.clone()).collect();
        assert!(germa.len() > 20, "{germa:?}");
        for text in ["GERMA 66", "germa 66", "66 germa"] {
            let ids = found(&db, text);
            let missing: Vec<_> = germa.iter().filter(|id| !ids.contains(id)).collect();
            assert!(missing.is_empty(), "{text} misses {missing:?}");
        }
        assert!(!found(&db, "germa 6").contains(&germa[0]) || db.def(db.idx(&germa[0]).expect("it")).cost == 6, "a number is the whole number");
    }

    #[test]
    fn every_word_must_match_in_any_order() {
        let db = db();
        let both = found(&db, "black blocker 4");
        assert!(!both.is_empty());
        let ctx = Ctx::new(&db, printed());
        for id in &both {
            let def = db.def(db.idx(id).expect("a card"));
            assert!(Keyword::Blocker.has(&ctx, def) || plain(&def.name).contains("blocker"), "{id}");
            assert!(def.cost == 4 || def.power == 4 || def.counter == 4, "{id}: a lone 4 is a cost, a power or a counter");
        }
        let sure: Vec<String> = real(&db)
            .into_iter()
            .filter(|d| d.colors.contains(&CardColor::Black) && Keyword::Blocker.has(&ctx, d) && d.cost == 4)
            .map(|d| d.id.clone())
            .collect();
        assert!(!sure.is_empty(), "a black Blocker of cost 4 exists");
        assert!(sure.iter().all(|id| both.contains(id)), "every black Blocker of cost 4 is found");
        let mut again = found(&db, "4 blocker black");
        let mut once = both.clone();
        again.sort();
        once.sort();
        assert_eq!(once, again, "order doesn't matter");
        assert!(found(&db, "black blocker").len() > both.len(), "more words, fewer cards");
    }

    #[test]
    fn the_effect_is_searched_by_the_card_data_and_by_the_printed_text() {
        let db = db();
        let ctx = Ctx::new(&db, printed());
        for (word, key) in [
            ("blocker", Keyword::Blocker),
            ("banish", Keyword::Banish),
            ("trigger", Keyword::Trigger),
            ("on play", Keyword::OnPlay),
            ("when attacking", Keyword::WhenAttacking),
            ("on k.o.", Keyword::OnKo),
            ("counter", Keyword::Counter),
        ] {
            let ids = found(&db, word);
            let by_data: Vec<&CardDef> = real(&db).into_iter().filter(|d| key.in_data(d) == Some(true)).collect();
            assert!(!by_data.is_empty(), "some card has {word} in its data");
            for def in by_data {
                assert!(ids.contains(&def.id), "{word} finds {} by its data", def.id);
            }
        }
        let with_text = real(&db).into_iter().find(|d| ctx.text(d).is_some_and(|t| t.effect.len() > 60)).expect("a card with printed text");
        let text = ctx.text(with_text).expect("text");
        let words: Vec<&str> = text.effect.split_whitespace().filter(|w| w.chars().all(char::is_alphabetic) && w.len() > 5).take(2).collect();
        assert!(!words.is_empty(), "{}", text.effect);
        let query = words.join(" ");
        assert!(found(&db, &query).contains(&with_text.id), "{query} finds {}", with_text.id);
        let blocker = real(&db).into_iter().find(|d| Keyword::Blocker.in_data(d) == Some(true)).expect("a Blocker");
        let mut bare = blocker.clone();
        bare.text = None;
        let empty = Printed::default();
        let f = Filters { text: "blocker".to_owned(), ..Filters::default() };
        assert!(f.keeps(&Ctx::new(&db, &empty), &bare), "a card with no printed text is found by its data");
    }

    /// The official card list's words change what the deck builder finds by text and by keyword for
    /// the cards of that file, and for no other card.
    #[test]
    fn the_official_words_move_only_the_cards_of_the_official_file() {
        let db = db();
        let read = |name: &str| std::fs::read_to_string(optcg_cards::repo_path("data").join(name)).unwrap_or_default();
        let mut before = Printed::default();
        before.add(&read("card_text_1.46b.jsonl"));
        before.add(&read("card_text.jsonl"));
        let after = printed();
        let official: std::collections::BTreeSet<String> = read("card_text_checks.jsonl")
            .lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok()?["id"].as_str().map(str::to_owned))
            .collect();
        let queries = ["blocker", "your opponent chooses", "rested don", "trigger", "return", "draw 2", "rush", "k.o.", "rest", "uta", "on play", "counter"];
        let mut moved = std::collections::BTreeSet::new();
        for def in real(&db) {
            let (a, b) = (Ctx::new(&db, &before), Ctx::new(&db, after));
            let mut same = Keyword::ALL.iter().all(|k| k.in_print(&a, def) == k.in_print(&b, def));
            for q in queries {
                let f = Filters { text: q.to_owned(), ..Filters::default() };
                same &= f.keeps(&a, def) == f.keeps(&b, def);
            }
            if !same {
                moved.insert(def.id.clone());
            }
        }
        assert!(!moved.is_empty(), "the official words change something");
        assert!(moved.iter().all(|id| official.contains(id)), "a card outside the official file moved: {moved:?}");
        let f = Filters { text: "your opponent chooses".to_owned(), ..Filters::default() };
        let (old, new) = (f.keeps(&Ctx::new(&db, &before), db.def(db.idx("OP09-058").unwrap())), f.keeps(&Ctx::new(&db, after), db.def(db.idx("OP09-058").unwrap())));
        assert!(new && !old, "OP09-058 is found by its official words only");
    }

    #[test]
    fn the_keywords_of_the_data_and_of_the_printed_text_are_compared() {
        let db = db();
        let ctx = Ctx::new(&db, printed());
        let mut report = String::new();
        for key in Keyword::ALL {
            let (mut both, mut data_only, mut print_only, mut texts) = (0, 0, 0, 0);
            for def in real(&db) {
                if ctx.text(def).is_none() {
                    continue;
                }
                texts += 1;
                match (key.in_data(def), key.in_print(&ctx, def)) {
                    (Some(true), true) => both += 1,
                    (Some(true), false) => data_only += 1,
                    (_, true) => print_only += 1,
                    _ => {}
                }
            }
            let data = if key.in_data(real(&db)[0]).is_some() { "data" } else { "no data" };
            report += &format!("{:28} {data:8} both {both:4}  data only {data_only:4}  print only {print_only:4}  of {texts}\n", key.label());
        }
        eprintln!("{report}");
        assert!(report.lines().count() == 20);
    }

    #[test]
    fn a_black_leader_shows_only_black_cards() {
        let db = db();
        let ctx = Ctx::new(&db, printed());
        let base = Filters::base(Some(db.def(db.idx("OP09-081").expect("Teach"))));
        assert_eq!(base.colors, vec![CardColor::Black]);
        assert_eq!(base.kinds, vec![CardKind::Character, CardKind::Event, CardKind::Stage]);
        let list = shown(&db, "OP09-081", &base);
        assert!(list.len() > 100);
        let leader = db.def(db.idx("OP09-081").expect("Teach"));
        for &c in &list {
            let def = db.def(c);
            assert!(def.colors.contains(&CardColor::Black), "{} is black", def.id);
            assert!(fits_leader(leader, def, DeckFormat::Standard, &db));
        }
        let mut two = db.def(db.idx("OP09-089").expect("a black card")).clone();
        two.colors = vec![CardColor::Black, CardColor::Red];
        assert!(base.keeps(&ctx, &two) && fits_leader(leader, &two, DeckFormat::Standard, &db), "a card of two colors, black first");
        two.colors = vec![CardColor::Red, CardColor::Black];
        assert!(base.keeps(&ctx, &two), "the color button matches either color");
        assert!(!fits_leader(leader, &two, DeckFormat::Standard, &db), "but fits_leader decides what the list holds, and its first color is red");
        let leaders_only = catalog(&ctx, None, DeckFormat::Standard, &Filters::base(None)).shown;
        assert!(leaders_only.iter().all(|&c| db.def(c).kind == CardKind::Leader));
        let all_kinds = shown(&db, "OP09-081", &Filters { kinds: vec![CardKind::Leader, CardKind::Character], ..Filters::default() });
        assert!(all_kinds.iter().all(|&c| db.def(c).kind != CardKind::Leader), "a Leader is no card for a deck's 50");
    }

    fn banned_here(db: &CardDb, def: &CardDef) -> bool {
        optcg_cards::banned(def, DeckFormat::Standard, db)
    }

    /// What a Leader's list holds against `fits_leader`, with its line, for one Leader.
    fn limited(db: &CardDb, leader: &str) -> (Vec<CardIdx>, String) {
        let ctx = Ctx::new(db, printed());
        let leader_idx = db.idx(leader).expect("the Leader");
        let leader_def = db.def(leader_idx);
        let list = shown(db, leader, &Filters::default());
        for &c in &list {
            assert!(fits_leader(leader_def, db.def(c), DeckFormat::Standard, db), "{} is in {leader}'s list", db.def(c).id);
        }
        let expected: Vec<CardIdx> = (0..db.len())
            .map(|i| CardIdx(i as u16))
            .filter(|&c| {
                let d = db.def(c);
                is_card(d) && fits_leader(leader_def, d, DeckFormat::Standard, db) && !banned_here(db, d)
            })
            .collect();
        assert_eq!(list.len(), expected.len(), "every card {leader} may use that Standard allows is in the list");
        (list, leader_line(&ctx, Some(leader_idx), DeckFormat::Standard))
    }

    #[test]
    fn nami_shows_only_east_blue_cards_of_her_color() {
        let db = db();
        let (list, line) = limited(&db, "P-117");
        assert_eq!(line, "Leader: Nami, only blue East Blue cards");
        let ctx = Ctx::new(&db, printed());
        assert!(!list.is_empty() && list.len() < 100, "{}", list.len());
        for c in list {
            let d = db.def(c);
            assert!(types_of(&ctx, d).iter().any(|t| plain(t) == "eastblue"), "{} {:?}", d.id, types_of(&ctx, d));
        }
    }

    #[test]
    fn luffy_only_alabasta() {
        let db = set_db("1.46b");
        let (list, line) = limited(&db, "ST37-001");
        assert!(line.starts_with("Leader: ") && line.contains(", only ") && line.ends_with(" Alabasta cards"), "{line}");
        let ctx = Ctx::new(&db, printed());
        assert!(list.iter().all(|&c| types_of(&ctx, db.def(c)).iter().any(|t| plain(t) == "alabasta")));
    }

    #[test]
    fn rayleigh_nothing_that_costs_5_or_more() {
        let db = db();
        let (list, line) = limited(&db, "OP12-001");
        assert!(line.contains("cards that cost 4 or less"), "{line}");
        assert!(list.iter().all(|&c| db.def(c).cost < 5));
    }

    #[test]
    fn imu_no_event_that_costs_2_or_more() {
        let db = db();
        let (list, line) = limited(&db, "OP13-079");
        assert!(line.contains("no Events that cost 2 or more"), "{line}");
        assert!(list.iter().all(|&c| db.def(c).kind != CardKind::Event || db.def(c).cost < 2));
        assert!(list.iter().any(|&c| db.def(c).kind == CardKind::Event), "cheap Events stay");
    }

    #[test]
    fn no_filter_search_or_sort_brings_in_a_card_the_leader_may_not_use() {
        let db = db();
        let nami = db.def(db.idx("P-117").expect("Nami"));
        let nasty = [
            Filters { text: "zoro".to_owned(), ..Filters::default() },
            Filters { kinds: vec![CardKind::Leader, CardKind::Character], ..Filters::default() },
            Filters { colors: COLORS.to_vec(), sort: Sort::Power, ..Filters::default() },
            Filters { show_banned: true, sort: Sort::Name, ..Filters::default() },
            Filters { keywords: Keyword::ALL.to_vec(), ..Filters::default() },
        ];
        for f in nasty {
            for &c in &shown(&db, "P-117", &f) {
                assert!(fits_leader(nami, db.def(c), DeckFormat::Standard, &db), "{:?} brings in {}", f, db.def(c).id);
            }
        }
    }

    #[test]
    fn two_chips_in_one_button_widen_and_two_buttons_narrow() {
        let db = db();
        let base = Filters::base(Some(db.def(db.idx("OP09-081").expect("Teach"))));
        let n = |f: &Filters| shown(&db, "OP09-081", f).len();
        let mut one = base.clone();
        flip(&mut one.costs, 4);
        let mut two = one.clone();
        flip(&mut two.costs, 5);
        assert!(n(&two) > n(&one) && n(&one) > 0, "a second cost widens");
        let mut narrowed = two.clone();
        flip(&mut narrowed.kinds, CardKind::Character);
        flip(&mut narrowed.kinds, CardKind::Stage);
        assert!(n(&narrowed) < n(&two), "a second button narrows: only Events now");
        assert!(shown(&db, "OP09-081", &narrowed).iter().all(|&c| db.def(c).kind == CardKind::Event));
        flip(&mut two.costs, 5);
        assert_eq!(two, one, "a chip switches off again");
        assert_eq!(one.on(Group::Cost), 1);
        assert_eq!(base.on(Group::Color), 1);
        assert_eq!(base.on(Group::Type), 3);
        assert_eq!(one.user_set(&base), 1, "Clear counts what the person set, not the Leader's color and type");
        let mut more = one.clone();
        more.text = "pirates".to_owned();
        more.working_only = true;
        flip(&mut more.kinds, CardKind::Event);
        assert_eq!(more.on(Group::More), 1);
        assert_eq!(more.user_set(&base), 4, "a cost, the words, Works already and a Type taken off");
        assert_eq!(more.cleared(&base), base, "Clear gives back the Leader's color and type");
        let sorted = Filters { sort: Sort::Name, ..more.clone() };
        assert_eq!(sorted.cleared(&base).sort, Sort::Name, "Clear keeps the order the person chose");
    }

    /// The [Double Attack] filter reads the passives too (check 1.15): Doberman has it printed on the card,
    /// Ryuma with a DON!!, and EB04-023 Chaka & Pell in a passive whose [On Play] repeats the setting.
    #[test]
    fn the_double_attack_filter_finds_a_double_attack_a_card_has_of_itself() {
        let db = db();
        for id in ["OP18-106", "OP10-094", "P-003", "EB04-023", "OP06-022"] {
            let def = db.def(db.idx(id).expect("a card"));
            assert_eq!(Keyword::DoubleAttack.in_data(def), Some(true), "{id}");
        }
        let plain = db.def(db.idx("OP02-060").expect("a card"));
        assert_eq!(Keyword::DoubleAttack.in_data(plain), Some(false));
    }

    #[test]
    fn a_keyword_a_type_a_set_a_power_an_attribute_and_a_block_each_narrow() {
        let db = db();
        let ctx = Ctx::new(&db, printed());
        let base = Filters::base(Some(db.def(db.idx("OP09-081").expect("Teach"))));
        let list = |f: &Filters| shown(&db, "OP09-081", f);
        let all = list(&base).len();
        let mut f = base.clone();
        f.keywords = vec![Keyword::Blocker];
        let blockers = list(&f);
        assert!(!blockers.is_empty() && blockers.len() < all);
        assert!(blockers.iter().all(|&c| Keyword::Blocker.has(&ctx, db.def(c))));
        f.keywords = vec![Keyword::Blocker, Keyword::Banish];
        assert!(list(&f).len() > blockers.len(), "two keywords widen");
        let mut f = base.clone();
        f.archetypes = vec!["Blackbeard Pirates".to_owned()];
        let pirates = list(&f);
        assert!(!pirates.is_empty() && pirates.iter().all(|&c| types_of(&ctx, db.def(c)).iter().any(|t| plain(t) == "blackbeardpirates")));
        let mut f = base.clone();
        f.sets = vec!["OP09".to_owned()];
        assert!(list(&f).iter().all(|&c| db.def(c).id.starts_with("OP09-")));
        let mut f = base.clone();
        f.powers = vec![5000];
        let five = list(&f);
        assert!(!five.is_empty() && five.iter().all(|&c| db.def(c).power == 5000));
        let mut f = base.clone();
        f.attributes = vec!["Strike".to_owned(), "Slash".to_owned()];
        let hit = list(&f);
        assert!(!hit.is_empty() && hit.iter().all(|&c| {
            let have = attributes_of(&ctx, db.def(c));
            have.contains(&"Strike") || have.contains(&"Slash")
        }), "a card with two matches either");
        let mut f = base.clone();
        f.blocks = vec![3];
        let block3 = list(&f);
        assert!(!block3.is_empty() && block3.iter().all(|&c| block_of(db.def(c), &db) == 3));
        assert_eq!(block_label(999), "X");
        assert_eq!(block_label(3), "3");
        assert!(BLOCKS.contains(&999), "X is offered");
        let archetypes = catalog(&ctx, db.idx("OP09-081"), DeckFormat::Standard, &base).types;
        assert!(archetypes.contains(&"Blackbeard Pirates".to_owned()), "{archetypes:?}");
        let nami = catalog(&ctx, db.idx("P-117"), DeckFormat::Standard, &Filters::base(Some(db.def(db.idx("P-117").expect("Nami"))))).types;
        assert!(nami.contains(&"East Blue".to_owned()) && nami.len() < archetypes.len() + 50, "with a Leader only the types its cards have");
    }

    #[test]
    fn standard_hides_banned_cards_and_a_chip_brings_them_back() {
        let db = db();
        let ctx = Ctx::new(&db, printed());
        let all = |format, show_banned| {
            let f = Filters { show_banned, ..Filters::default() };
            catalog(&ctx, db.idx("OP09-081"), format, &f)
        };
        let hidden = all(DeckFormat::Standard, false);
        let with = all(DeckFormat::Standard, true);
        let unlimited = all(DeckFormat::Unlimited, false);
        let moria = db.idx("OP06-086").expect("Moria");
        assert!(banned_here(&db, db.def(moria)), "Moria is banned in Standard");
        assert!(!hidden.shown.contains(&moria));
        assert!(with.shown.contains(&moria), "Show banned brings it back");
        assert!(unlimited.shown.contains(&moria), "Unlimited hides nothing");
        assert!(hidden.shown.iter().all(|&c| !banned_here(&db, db.def(c))));
        assert_eq!(hidden.fit, hidden.shown.len(), "the count is what the list offers");
        assert_eq!(hidden.total, with.total, "the whole set's count doesn't change");
    }

    #[test]
    fn the_list_sorts_by_set_cost_power_or_name() {
        let db = db();
        let ctx = Ctx::new(&db, printed());
        let teach = db.idx("OP09-081");
        let list = |sort| catalog(&ctx, teach, DeckFormat::Standard, &Filters { sort, ..Filters::default() }).shown;
        let newest = list(Sort::Newest);
        let costs: Vec<i8> = list(Sort::Cost).iter().map(|&c| db.def(c).cost).collect();
        assert!(costs.windows(2).all(|w| w[0] <= w[1]), "cheapest first");
        let powers: Vec<i32> = list(Sort::Power).iter().map(|&c| db.def(c).power).collect();
        assert!(powers.windows(2).all(|w| w[0] >= w[1]), "strongest first");
        let names: Vec<String> = list(Sort::Name).iter().map(|&c| plain(&db.def(c).name)).collect();
        assert!(names.windows(2).all(|w| w[0] <= w[1]), "A to Z");
        let key = |c: &CardIdx| order(&db.def(*c).id);
        assert!(newest.windows(2).all(|w| key(&w[0]) <= key(&w[1])), "newest set first, as before");
        let leaders = catalog(&ctx, None, DeckFormat::Standard, &Filters { sort: Sort::Name, ..Filters::default() }).shown;
        let mut seen_broken = false;
        for &c in &leaders {
            assert!(!(works(db.def(c)) && seen_broken), "working Leaders come first in any order");
            seen_broken |= !works(db.def(c));
        }
        assert!(!Filters { sort: Sort::Cost, ..Filters::default() }.user_set(&Filters::default()) > 0);
    }

    #[test]
    fn an_empty_result_says_what_was_searched() {
        let base = Filters::default();
        let f = Filters { text: " zzz ".to_owned(), ..Filters::default() };
        let note = empty_note(&f, &base);
        assert!(note.contains("\"zzz\"") && note.contains("effects"), "{note}");
        assert!(!note.contains("filters"));
        let both = Filters { text: "zzz".to_owned(), costs: vec![3], ..Filters::default() };
        assert!(empty_note(&both, &base).contains("with these filters"));
        assert!(empty_note(&Filters { costs: vec![3], ..Filters::default() }, &base).starts_with("No card matches these filters"));
    }
}
