//! What an effect step asks me to do, in words (ruling R25): the prompt line, and the verb on
//! each button that picks a card. They come from the step's printed data, which core gives only
//! to the seat deciding and only when that seat knows the card whose effect it is.

use optcg_cards::v3::{Effect, Target};
use optcg_cards::{CardDb, CardIdx};
use optcg_core::actions::ButtonKind;
use optcg_core::effects::{EffectStep, ORDER_BASE};
use optcg_core::{Action, Game, Seat, Uid};

/// The center prompt's line for the effect asking me to choose cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepLine {
    pub text: String,
    /// The source card's effect text, when the step's data can't be put in words.
    pub effect_text: Option<String>,
}

/// What a step does to the cards chosen. A step with none of these, or with several, can't be put
/// in words.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Deed {
    MakeRoom,
    Play,
    Trash,
    ToHand,
    ToBottom,
    Negate,
    CantAttack,
    Power(i32),
    BattlePower(i32),
    Unblockable,
}

impl Deed {
    fn of(step: &EffectStep) -> Option<Deed> {
        if step.make_room {
            return Some(Deed::MakeRoom);
        }
        let e: &Effect = &step.effect;
        let mut deeds = [
            (e.deploy_character, Deed::Play),
            (e.trash_card, Deed::Trash),
            (e.send_to_hand, Deed::ToHand),
            (e.send_to_deck_bottom, Deed::ToBottom),
            (e.silence, Deed::Negate),
            (e.cant_attack, Deed::CantAttack),
            (e.buff_power != 0, Deed::Power(e.buff_power)),
            (
                e.buff_combat_power != 0,
                Deed::BattlePower(e.buff_combat_power),
            ),
            (e.gain_unblockable, Deed::Unblockable),
        ]
        .into_iter()
        .filter_map(|(on, deed)| on.then_some(deed));
        match (deeds.next(), deeds.next()) {
            (Some(deed), None) => Some(deed),
            _ => None,
        }
    }

    /// The button's words for the card named `name`, which lies `from`. Only a card going to
    /// the hand needs to know where it lies.
    fn label(self, name: &str, from: Option<From>) -> Option<String> {
        Some(match self {
            Deed::MakeRoom => format!("Trash {name} to make room"),
            Deed::Play => format!("Play {name}"),
            Deed::Trash => format!("Trash {name}"),
            Deed::ToHand if from? == From::Field => format!("Return {name} to the hand"),
            Deed::ToHand => format!("Add {name} to your hand"),
            Deed::ToBottom => format!("Place {name} at the bottom of the deck"),
            Deed::Negate if name == IT => "Negate its effects".to_owned(),
            Deed::Negate => format!("Negate {name}'s effects"),
            Deed::CantAttack => format!("Stop {name} from attacking"),
            Deed::Power(n) | Deed::BattlePower(n) => format!("Give {name} {} power", signed(n)),
            Deed::Unblockable => format!("Give {name} [Unblockable]"),
        })
    }

    /// The prompt line's words for the cards `noun`, which lie `from` (`whence` says where).
    fn phrase(self, noun: &str, from: From, whence: &str) -> String {
        match self {
            Deed::MakeRoom => MAKE_ROOM.to_owned(),
            Deed::Play => format!("play {noun}{whence}"),
            Deed::Trash => format!("trash {noun}{whence}"),
            Deed::ToHand if from == From::Field => format!("return {noun} to the owner's hand"),
            Deed::ToHand => format!("add {noun} to your hand{whence}"),
            Deed::ToBottom => format!("place {noun} at the bottom of the owner's deck{whence}"),
            Deed::Negate => format!("negate the effects of {noun}"),
            Deed::CantAttack => format!("stop {noun} from attacking"),
            Deed::Power(n) => format!("give {noun} {} power", signed(n)),
            Deed::BattlePower(n) => format!("give {noun} {} power during this battle", signed(n)),
            Deed::Unblockable => format!("give {noun} [Unblockable]"),
        }
    }

    /// The send button's words for `cards` ("2 cards"), which lie `from`, picked together.
    fn many(self, cards: &str, from: Option<From>) -> String {
        match self {
            Deed::MakeRoom | Deed::Trash => format!("Trash {cards}"),
            Deed::Play => format!("Play {cards}"),
            Deed::ToHand if from == Some(From::Field) => format!("Return {cards} to the hand"),
            Deed::ToHand => format!("Add {cards} to your hand"),
            Deed::ToBottom => format!("Place {cards} at the bottom of the deck"),
            Deed::Negate => format!("Negate the effects of {cards}"),
            Deed::CantAttack => format!("Stop {cards} from attacking"),
            Deed::Power(n) | Deed::BattlePower(n) => format!("Give {cards} {} power", signed(n)),
            Deed::Unblockable => format!("Give {cards} [Unblockable]"),
        }
    }
}

/// The card a button names, when the button sits right under that card.
const IT: &str = "it";

const MAKE_ROOM: &str = "your Character area is full, so trash 1 of your Characters to make room";

/// A power change as card text prints it: +2000, −3000.
fn signed(n: i32) -> String {
    if n < 0 {
        format!("\u{2212}{}", -n)
    } else {
        format!("+{n}")
    }
}

/// Where a step's cards lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum From {
    Field,
    Hand,
    Look,
    Trash,
}

impl From {
    fn of(t: &Target) -> Option<From> {
        let field = t.deployed_character || t.leader;
        match (field, t.hand_card, t.top_deck_card, t.trash_card) {
            (true, false, false, false) => Some(From::Field),
            (false, true, false, false) => Some(From::Hand),
            (false, false, true, false) => Some(From::Look),
            (false, false, false, true) => Some(From::Trash),
            _ => None,
        }
    }
}

/// "your ", "your opponent's " or "", by the target's side.
fn whose(t: &Target) -> &'static str {
    match (t.friendly_only, t.enemy_only) {
        (true, false) => "your ",
        (false, true) => "your opponent's ",
        _ => "",
    }
}

/// "a, b or c".
fn either(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

/// "a, b and c".
fn all(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

const KINDS: [&str; 4] = ["Leader", "Character", "Event", "Stage"];
const COLORS: [&str; 6] = ["red", "green", "blue", "purple", "black", "yellow"];

/// The type a category id stands for: the one type every card of that category has, or, when
/// those cards share several, the one of them the source card's text names. `None` when neither
/// settles it.
fn type_name(db: &CardDb, category: u16, source_text: &str) -> Option<String> {
    let mut shared: Option<Vec<String>> = None;
    for i in 0..db.len() {
        let def = db.def(CardIdx(i as u16));
        let Some(text) = def
            .text
            .as_ref()
            .filter(|_| def.categories.contains(&category))
        else {
            continue;
        };
        shared = Some(match shared {
            None => text.types.clone(),
            Some(s) => s.into_iter().filter(|t| text.types.contains(t)).collect(),
        });
    }
    let shared = shared?;
    if let [one] = shared.as_slice() {
        return Some(one.clone());
    }
    let named: Vec<&String> = shared
        .iter()
        .filter(|t| source_text.contains(t.as_str()))
        .collect();
    match named.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

/// The cards a step may choose, as card text words them, without where they lie: "up to 1 of
/// your opponent's Characters with a cost of 6 or less", "1 {Cross Guild} type Character card".
/// `None` when a part of the filter can't be put in words.
fn noun(t: &Target, exact: bool, from: From, db: &CardDb, source_text: &str) -> Option<String> {
    let n = t.target_count;
    if n == 0 || !t.only_names.is_empty() && from != From::Field {
        return None;
    }
    let count = if exact {
        n.to_string()
    } else {
        format!("up to {n}")
    };
    let types = t
        .only_categories
        .iter()
        .map(|&c| type_name(db, c, source_text).map(|name| format!("{{{name}}}")))
        .collect::<Option<Vec<String>>>()?;
    let colors = t
        .only_colors
        .iter()
        .map(|&c| COLORS.get(usize::from(c)).map(|s| (*s).to_owned()))
        .collect::<Option<Vec<String>>>()?;
    let mut adjectives = String::new();
    if !colors.is_empty() {
        adjectives.push_str(&either(&colors));
        adjectives.push(' ');
    }
    if !types.is_empty() {
        adjectives.push_str(&either(&types));
        adjectives.push_str(" type ");
    }
    let kinds = t
        .only_types
        .iter()
        .map(|&k| KINDS.get(usize::from(k)).map(|s| (*s).to_owned()))
        .collect::<Option<Vec<String>>>()?;
    let plural = n != 1;
    let head = if from == From::Field {
        let kinds = if !t.only_names.is_empty() {
            either(
                &t.only_names
                    .iter()
                    .map(|n| format!("[{n}]"))
                    .collect::<Vec<_>>(),
            )
        } else if !kinds.is_empty() {
            either(&kinds)
        } else {
            match (t.leader, t.deployed_character) {
                (true, true) => "Leader or Character".to_owned(),
                (true, false) => "Leader".to_owned(),
                _ => "Character".to_owned(),
            }
        };
        let side = whose(t);
        let s = if t.only_names.is_empty() && (plural || !side.is_empty()) {
            "s"
        } else {
            ""
        };
        if side.is_empty() {
            format!("{count} {adjectives}{kinds}{s}")
        } else {
            format!("{count} of {side}{adjectives}{kinds}{s}")
        }
    } else {
        let kind = if kinds.is_empty() {
            String::new()
        } else {
            format!("{} ", either(&kinds))
        };
        let s = if plural { "s" } else { "" };
        format!("{count} {adjectives}{kind}card{s}")
    };
    let mut with = Vec::new();
    if t.no_duplicate_names {
        with.push("different card names".to_owned());
    }
    for (n, words) in [
        (t.cost_or_less, "a cost of {} or less"),
        (t.cost_or_more, "a cost of {} or more"),
        (t.original_cost_or_less, "a base cost of {} or less"),
        (t.combined_cost_x_or_less, "a total cost of {} or less"),
    ] {
        if n > 0 {
            with.push(words.replace("{}", &n.to_string()));
        }
    }
    if t.cost_zero {
        with.push("a cost of 0".to_owned());
    }
    let mut out = head;
    if !with.is_empty() {
        out.push_str(" with ");
        out.push_str(&all(&with));
    }
    if !t.not_names.is_empty() {
        let names: Vec<String> = t.not_names.iter().map(|n| format!("[{n}]")).collect();
        out.push_str(&format!(" other than {}", either(&names)));
    }
    Some(out)
}

/// " from your hand", " from the cards you're looking at", and so on; nothing for the field.
fn whence(t: &Target, from: From) -> Option<String> {
    Some(match from {
        From::Field => String::new(),
        From::Look => " from the cards you're looking at".to_owned(),
        From::Hand | From::Trash => {
            let side = whose(t);
            if side.is_empty() {
                return None;
            }
            let area = if from == From::Hand { "hand" } else { "trash" };
            format!(" from {side}{area}")
        }
    })
}

/// The line for the effect asking `me` to choose cards, while it asks. It names the effect's card
/// and the step's number, then what this choice does. When the data can't be put in words, it
/// says "choose" and carries the card's effect text.
pub fn step_line(game: &Game, me: Seat) -> Option<StepLine> {
    let step = game.effect_step(me)?;
    let source = game.resolving_for(me)?;
    let db = game.db();
    let def = db.def(game.card(source).card);
    let effect_text = def.text.as_ref().map_or("", |t| t.effect.as_str());
    let head = if step.steps > 1 {
        format!(
            "{}'s effect, step {} of {}",
            def.name, step.number, step.steps
        )
    } else {
        format!("{}'s effect", def.name)
    };
    let t = &step.target;
    let words = Deed::of(&step).and_then(|deed| {
        if deed == Deed::MakeRoom {
            return Some(MAKE_ROOM.to_owned());
        }
        let from = From::of(t)?;
        let noun = noun(t, step.exact, from, db, effect_text)?;
        Some(deed.phrase(&noun, from, &whence(t, from)?))
    });
    Some(match words {
        Some(words) => StepLine {
            text: format!("{head}: {words}."),
            effect_text: None,
        },
        None => {
            let n = t.target_count;
            let count = if step.exact {
                n.to_string()
            } else {
                format!("up to {n}")
            };
            let s = if n == 1 { "" } else { "s" };
            StepLine {
                text: format!("{head}: choose {count} card{s}."),
                effect_text: (!effect_text.is_empty()).then(|| effect_text.to_owned()),
            }
        }
    })
}

/// A step of mine that picks two or more cards (ruling R39): the board selects its cards and
/// sends them with one button.
#[derive(Clone, Debug, PartialEq)]
pub struct ManyPicks {
    /// The cards the step offers now, in the engine's order.
    pub cards: Vec<Uid>,
    /// The most cards it takes now: its count, or fewer when fewer can be picked one after
    /// another.
    pub most: usize,
    /// It takes exactly `most`. Otherwise it takes 1 to `most`, and its "Done choosing" ends it
    /// with none.
    pub exact: bool,
    deed: Option<Deed>,
    from: Option<From>,
}

impl ManyPicks {
    /// Whether `n` selected cards can be sent.
    pub fn takes(&self, n: usize) -> bool {
        if self.exact {
            n == self.most
        } else {
            (1..=self.most).contains(&n)
        }
    }

    /// The send button's words with `selected` cards selected: "Trash 2 cards". An up-to step
    /// with none selected says how many it takes: "Trash up to 2 cards".
    pub fn button(&self, selected: usize) -> String {
        let (n, count) = match (self.exact, selected) {
            (false, 0) => (self.most, format!("up to {}", self.most)),
            (false, n) => (n, n.to_string()),
            (true, _) => (self.most, self.most.to_string()),
        };
        let cards = format!("{count} card{}", if n == 1 { "" } else { "s" });
        match self.deed {
            Some(deed) => deed.many(&cards, self.from),
            None => format!("Choose {cards}"),
        }
    }
}

/// Which step asks `me`: its card, its place in the effect and the cards it targets. A pick that
/// leaves the same key asking leaves the same step asking.
#[derive(PartialEq)]
pub(crate) struct StepKey {
    source: Uid,
    number: usize,
    steps: usize,
    target: Target,
}

pub(crate) fn step_key(game: &Game, me: Seat) -> Option<StepKey> {
    let step = game.effect_step(me)?;
    Some(StepKey {
        source: game.resolving_for(me)?,
        number: step.number,
        steps: step.steps,
        target: step.target,
    })
}

/// The card an option picks, when it picks a card and not which effect resolves first.
pub(crate) fn card_pick(a: &Action) -> Option<Uid> {
    match *a {
        Action::Pick(uid) if uid < ORDER_BASE => Some(uid),
        _ => None,
    }
}

/// `me`'s step when it picks two or more cards. Its count comes from the step's data, cut to as
/// many cards as can be picked one after another on a copy of the game, the first card offered
/// each time; so a step part done, or with fewer cards than its count, takes what it can.
pub fn many_picks(game: &Game, me: Seat) -> Option<ManyPicks> {
    let step = game.effect_step(me)?;
    let count = usize::from(step.target.target_count);
    if step.make_room || count < 2 {
        return None;
    }
    let key = step_key(game, me)?;
    let mut trial = game.clone();
    let mut most = 0;
    while most < count && step_key(&trial, me).as_ref() == Some(&key) {
        let Some(pick) = trial
            .decision()
            .options
            .iter()
            .copied()
            .find(|a| card_pick(a).is_some())
        else {
            break;
        };
        if trial.apply(&pick).is_err() {
            break;
        }
        most += 1;
    }
    (most >= 2).then(|| ManyPicks {
        cards: game
            .decision()
            .options
            .iter()
            .filter_map(card_pick)
            .collect(),
        most,
        exact: step.exact,
        deed: Deed::of(&step),
        from: From::of(&step.target),
    })
}

/// The words on a button: `label` names the card it acts on, and `short` stands under that card,
/// so it says "it" instead: "Add Kyo to your hand", "Add it to your hand".
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub label: String,
    pub short: String,
}

/// The words on the button of `action` for `seat`, whose engine label is `engine`: "Mulligan"
/// for the redraw, and the step's verb for a card an effect lets `seat` choose, named when `seat`
/// knows it. Anything else keeps the engine's words.
pub(crate) fn words(game: &Game, seat: Seat, action: &Action, engine: &str) -> Words {
    let same = |label: String| Words {
        short: label.clone(),
        label,
    };
    match *action {
        Action::Button {
            kind: ButtonKind::StartingHandMulligan,
            ..
        } => same("Mulligan".to_owned()),
        Action::Pick(uid) if uid < ORDER_BASE && game.card(uid).known[seat.index()].identity => {
            let name = &game.db().def(game.card(uid).card).name;
            let step = game.effect_step(seat);
            let say = |name: &str| {
                step.as_ref()
                    .and_then(|s| Deed::of(s)?.label(name, From::of(&s.target)))
            };
            match (say(name), say(IT)) {
                (Some(label), Some(short)) => Words { label, short },
                _ if engine == format!("Choose {name}") => Words {
                    label: engine.to_owned(),
                    short: "Choose it".to_owned(),
                },
                _ => same(engine.to_owned()),
            }
        }
        Action::Button {
            kind: ButtonKind::V3Choice,
            ..
        } => same(plain_choice(engine)),
        _ => same(engine.to_owned()),
    }
}

/// A branch button that the card data names by the sim's `ButtonChoiceType`, in words (ruling
/// R41): "Choose ButtonChoiceType.ConfirmRevealedCard" is "Confirm the reveal". Other
/// labels stay as they are.
fn plain_choice(engine: &str) -> String {
    let Some(name) = engine.strip_prefix("Choose ButtonChoiceType.") else {
        return engine.to_owned();
    };
    let words = match name {
        "ConfirmRevealedCard" => "Confirm the reveal",
        "TakeTopLife" => "Take the top Life card",
        "TakeBottomLife" => "Take the bottom Life card",
        "TopDeckToTop" => "Place them on top of the deck",
        "TopDeckToBottom" => "Place them at the bottom of the deck",
        _ => return spaced(name),
    };
    words.to_owned()
}

/// A name run together in camel case, as words: "PeekOppLife" is "Peek opp life".
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push(' ');
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
