//! The pop-up window as data (ruling R58): the five kinds of moment that open it (a search, a put-back, a
//! Life [Trigger], a trash pick, a pick among cards the table doesn't show), the cards it holds, and the words on it. It is built only for
//! the seat deciding, from what that seat may know, so a seat copy gives the same window.

use optcg_cards::CardIdx;
use optcg_cards::v3::Step;
use optcg_core::actions::ButtonKind;
use optcg_core::effects::EffectStep;
use optcg_core::{Action, Game, Seat, Uid, ZoneKind};

use crate::board::{ArrangeView, Boxes, CardBox, TRAY_CHOOSE, Tray, build_board_as};
use crate::options::OptionView;
use crate::session::done_option;
use crate::step::{Deed, ManyPicks, card_pick, verb};

/// Which moment the window is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopUpKind {
    /// Cards looked at, some of which may be taken.
    Search,
    /// Cards being put back in a deck, in an order I pick.
    PutBack,
    /// A Life card whose [Trigger] I may use.
    Trigger,
    /// A trash, shown whole, with some of its cards to take.
    TrashPick,
    /// Cards my options name that nothing on the table shows.
    Pick,
}

/// Which half of a search the window is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStep {
    /// Taking the cards the effect lets me take.
    Choose,
    /// Putting the rest back.
    Order,
}

/// What I take from the window's cards, or from the table when the step offers cards the window
/// doesn't draw (a "hand or trash" step offers my hand's cards too).
#[derive(Clone, Debug, PartialEq)]
pub struct Take {
    /// The cards my options pick, in the engine's order.
    pub offered: Vec<Uid>,
    /// The most cards the step takes now.
    pub most: usize,
    /// It takes exactly `most`. Otherwise it takes up to `most`, and `none` ends it.
    pub exact: bool,
    /// The send button's verb: "Take to hand", "Play".
    pub verb: &'static str,
    /// The option that takes nothing ("Done choosing"), by its index in the options. Always `None`
    /// in the bot's window, whatever `exact` says: that window has no buttons.
    pub none: Option<usize>,
}

/// The two buttons of a Life [Trigger], by their index in the options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriggerChoice {
    pub use_it: usize,
    pub dont: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopUp {
    pub kind: PopUpKind,
    pub title: String,
    /// The card whose effect it is, when I know which it is.
    pub source: Option<CardBox>,
    /// Where the cards come from and go, in words. Left out when the effect's data can't say.
    pub flow: Option<String>,
    pub step: Option<SearchStep>,
    /// The cards it shows. A put-back shows none here: `Board::arrange` holds them.
    pub cards: Vec<CardBox>,
    pub take: Option<Take>,
    pub trigger: Option<TriggerChoice>,
    /// Where each card comes from, in words ("Hand", "Trash"), only when the window also offers
    /// cards of my hand. A window whose cards all come from one zone has none.
    pub marks: Vec<(Uid, &'static str)>,
}

/// What `build_board` has built before the window: the seat's view of the moment.
pub(crate) struct Seen<'a> {
    /// The seat deciding, whose view and options these are.
    pub me: Seat,
    /// The seat the window is drawn for: every "your" in its words is this seat's.
    pub viewer: Seat,
    pub my_decision: bool,
    /// The Life card a [Trigger] is asked about or resolving, as printed.
    pub trigger: Option<CardIdx>,
    pub options: &'a [OptionView],
    pub arrange: Option<&'a ArrangeView>,
    pub tray: Option<&'a Tray>,
    pub many: Option<&'a ManyPicks>,
}

/// The effect resolving now, as far as `me` may know it.
struct Moment<'a> {
    game: &'a Game,
    boxes: &'a Boxes<'a>,
    seen: &'a Seen<'a>,
    /// The step asking `me` to choose cards.
    step: Option<EffectStep>,
    source: Option<CardBox>,
    /// The resolving action's steps; none when `me` doesn't know the card.
    steps: &'a [Step],
}

/// `me`'s window while `me` decides, by the first moment that fits (ruling R58).
pub(crate) fn popup(game: &Game, boxes: &Boxes, seen: &Seen) -> Option<PopUp> {
    if !seen.my_decision {
        return None;
    }
    let me = seen.me;
    let source = game.resolving_for(me);
    let steps: &[Step] = match (source, game.effect()) {
        (Some(_), Some(e)) => {
            &game.db().def(game.card(e.card).card).actions[usize::from(e.action)].steps
        }
        _ => &[],
    };
    let m = Moment {
        game,
        boxes,
        seen,
        step: game.effect_step(me),
        source: source.map(|u| boxes.by_uid(u)),
        steps,
    };
    // An effect plays a Character and my area is full: the question is about my Characters, which
    // lie on the table. A window would stand over them, and its button sends only its own cards.
    if m.step.as_ref().is_some_and(|s| s.make_room) {
        return None;
    }
    m.trigger()
        .or_else(|| m.put_back())
        .or_else(|| m.trash_pick())
        .or_else(|| m.search())
        .or_else(|| m.pick())
}

/// The bot's window in a replay with Show everything on (ruling R67): the bot's search, trash
/// pick or pick among cards, worded from `me`'s side, with the cards it offers and no buttons.
/// `None` unless `show_all` is on and the bot decides, and for its put-backs and [Trigger]s.
pub fn bot_window(game: &Game, me: Seat, show_all: bool) -> Option<PopUp> {
    if !show_all {
        return None;
    }
    let bot = me.other();
    if game.outcome().is_some() || game.decision().actor != bot {
        return None;
    }
    let mut window = build_board_as(game, bot, me, false).popup?;
    match window.kind {
        PopUpKind::Search | PopUpKind::TrashPick | PopUpKind::Pick => {
            if let Some(take) = &mut window.take {
                take.none = None;
            }
            Some(window)
        }
        PopUpKind::PutBack | PopUpKind::Trigger => None,
    }
}

/// "{source}'s effect · {what}", or "{What}" alone when `me` doesn't know the source.
fn titled(source: Option<&CardBox>, what: &str) -> String {
    match source {
        Some(card) => format!("{}'s effect · {what}", card.name),
        None => {
            let mut chars = what.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        }
    }
}

/// The cards my options pick, in the engine's order.
fn offered(options: &[OptionView]) -> Vec<Uid> {
    options.iter().filter_map(|o| card_pick(&o.action)).collect()
}

impl Moment<'_> {
    fn window(&self, kind: PopUpKind, what: &str) -> PopUp {
        PopUp {
            kind,
            title: titled(self.source.as_ref(), what),
            source: self.source.clone(),
            flow: None,
            step: None,
            cards: Vec::new(),
            take: None,
            trigger: None,
            marks: Vec::new(),
        }
    }

    /// The cards of my own hand that `picks` offers and the window doesn't draw. Only the viewer's
    /// own hand: the AI's hand is never drawn in my window.
    fn hand_offers(&self, picks: &[Uid], drawn: &[CardBox]) -> Vec<Uid> {
        if self.seen.me != self.seen.viewer {
            return Vec::new();
        }
        let hand: Vec<Uid> = self.game.zone(self.seen.me, ZoneKind::Hand).into_iter().map(|(u, _)| u).collect();
        let drawn: Vec<Uid> = drawn.iter().filter_map(|b| b.uid).collect();
        hand_cards(picks, &hand, &drawn)
    }

    /// Where a card of the window lies, in a word.
    fn zone_word(&self, u: Uid) -> Option<&'static str> {
        let owner = self.game.card(u).owner;
        let mine = owner == self.seen.viewer;
        [ZoneKind::Hand, ZoneKind::Trash, ZoneKind::Deck, ZoneKind::Life].into_iter().find_map(|z| {
            self.game.zone(owner, z).iter().any(|(x, _)| *x == u).then_some(match (z, mine) {
                (ZoneKind::Hand, true) => "Hand",
                (ZoneKind::Hand, false) => "AI's hand",
                (ZoneKind::Trash, true) => "Trash",
                (ZoneKind::Trash, false) => "AI's trash",
                (ZoneKind::Deck, true) => "Deck",
                (ZoneKind::Deck, false) => "AI's deck",
                (_, true) => "Life",
                (_, false) => "AI's Life",
            })
        })
    }

    /// `window` with my hand's offered cards drawn first, each card marked with its zone. A window
    /// with no hand card to add is returned as it is.
    fn with_hand(&self, mut window: PopUp) -> PopUp {
        let Some(take) = &window.take else { return window };
        let extra = self.hand_offers(&take.offered, &window.cards);
        if extra.is_empty() {
            return window;
        }
        let mut cards: Vec<CardBox> = extra.iter().map(|&u| self.boxes.by_uid(u)).collect();
        cards.append(&mut window.cards);
        window.marks = cards.iter().filter_map(|b| b.uid).filter_map(|u| Some((u, self.zone_word(u)?))).collect();
        window.cards = cards;
        // "Trash → Field up to 1" now names both zones the cards come from.
        if let Some(flow) = &window.flow {
            for (from, both) in [("Trash", "Hand or trash"), ("Deck", "Hand or deck")] {
                if let Some(rest) = flow.strip_prefix(from) {
                    window.flow = Some(format!("{both}{rest}"));
                    break;
                }
            }
        }
        window
    }

    /// "your deck" when the deciding seat is the viewer, else "the AI's deck".
    fn deck_owner(&self) -> &'static str {
        if self.seen.me == self.seen.viewer {
            "your deck"
        } else {
            "the AI's deck"
        }
    }

    fn take(&self, offered: Vec<Uid>) -> Take {
        let (most, exact) = match self.seen.many {
            Some(m) => (m.most, m.exact),
            None => (1, self.step.as_ref().is_some_and(|s| s.exact)),
        };
        Take {
            offered,
            most,
            exact,
            verb: self.step.as_ref().map_or("Choose", verb),
            none: done_option(self.game, self.seen.me),
        }
    }

    /// The Life card I'm asked to use the [Trigger] of.
    fn trigger(&self) -> Option<PopUp> {
        let asked = self.game.trigger_question().is_some() || self.game.trigger_chance().is_some();
        let card = self.seen.trigger.filter(|_| asked)?;
        let button = |want: ButtonKind| {
            self.seen.options.iter().find_map(|o| {
                matches!(o.action, Action::Button { kind, .. } if kind == want).then_some(o.index)
            })
        };
        // A hit Life card's question at an attack, or the question of the Life card effect damage put in the hand.
        let choice = TriggerChoice {
            use_it: button(ButtonKind::Trigger).or_else(|| button(ButtonKind::TriggerOutOfOrder))?,
            dont: button(ButtonKind::NoTrigger).or_else(|| button(ButtonKind::NoTriggerOutOfOrder))?,
        };
        Some(PopUp {
            kind: PopUpKind::Trigger,
            title: if self.game.trigger_chance().is_some() {
                // The card is in the hand by then (review M6).
                "Life card now in your hand: use its [Trigger]?".to_owned()
            } else {
                "Life card: use its [Trigger]?".to_owned()
            },
            source: None,
            flow: None,
            step: None,
            cards: vec![self.boxes.printed(card)],
            take: None,
            trigger: Some(choice),
            marks: Vec::new(),
        })
    }

    /// Cards I'm putting back in a deck. Those of a search say so, with the search's words.
    fn put_back(&self) -> Option<PopUp> {
        let arrange = self.seen.arrange?;
        let of_the_look = self.game.put_back_table().is_some()
            && self
                .steps
                .iter()
                .any(|s| s.targets.iter().any(|t| t.top_deck_card));
        if !of_the_look {
            let end = if arrange.to_bottom { "bottom" } else { "top" };
            let what = format!("cards going to the {end} of {}", self.deck_owner());
            return Some(self.window(PopUpKind::PutBack, &what));
        }
        Some(PopUp {
            flow: flow_words(self.steps, from_trash(self.steps)),
            step: Some(SearchStep::Order),
            ..self.window(PopUpKind::PutBack, &self.look_words())
        })
    }

    /// "the top 4 cards of your deck": as many as the action looks at, else as many as there are
    /// in the look list.
    fn look_words(&self) -> String {
        let n = self
            .steps
            .iter()
            .map(|s| usize::from(s.effect.start_top_deck))
            .find(|&n| n > 0)
            .unwrap_or(self.game.shown().len());
        let theirs = self
            .game
            .shown()
            .first()
            .is_some_and(|&u| self.game.card(u).owner != self.seen.viewer);
        let deck = if theirs { "the AI's deck" } else { "your deck" };
        if n == 1 {
            format!("the top card of {deck}")
        } else {
            format!("the top {n} cards of {deck}")
        }
    }

    /// A step that picks from a trash, or from a look list made of one: the whole trash shows.
    fn trash_pick(&self) -> Option<PopUp> {
        let step = self.step.as_ref()?;
        let t = &step.target;
        if !(t.trash_card || t.top_deck_card && from_trash(self.steps)) {
            return None;
        }
        let me = self.seen.me;
        let picks = offered(self.seen.options);
        let holds = |seat: Seat| {
            self.game
                .zone(seat, ZoneKind::Trash)
                .iter()
                .any(|(u, _)| picks.contains(u))
        };
        let mut seats: Vec<Seat> = [me, me.other()].into_iter().filter(|&s| holds(s)).collect();
        if seats.is_empty() {
            seats.push(if t.enemy_only { me.other() } else { me });
        }
        let hand = !self.hand_offers(&picks, &[]).is_empty();
        let what = match (&seats[..], hand) {
            ([seat], true) if *seat == self.seen.viewer => "your hand and trash",
            ([_], true) => "your hand and the AI's trash",
            ([seat], false) if *seat == self.seen.viewer => "your trash",
            ([_], false) => "the AI's trash",
            (_, true) => "your hand and both trashes",
            _ => "both trashes",
        };
        let cards = seats
            .iter()
            .flat_map(|&s| self.game.zone(s, ZoneKind::Trash))
            .map(|(u, _)| self.boxes.by_uid(u))
            .collect();
        Some(self.with_hand(PopUp {
            flow: flow_words(self.steps, true),
            cards,
            take: Some(self.take(picks)),
            ..self.window(PopUpKind::TrashPick, what)
        }))
    }

    /// Cards I look at, with a step that picks from them or an option that picks one.
    fn search(&self) -> Option<PopUp> {
        // A card of the look list that was drawn into my own hand (OP14-044 reveals the top card and
        // draws it) is no card I look at any more, though the effect's look list still names it.
        let mine = self.game.zone(self.seen.me, ZoneKind::Hand);
        let mut look = self.game.shown_to(self.seen.me);
        look.retain(|u| !mine.iter().any(|(held, _)| held == u));
        let picks = offered(self.seen.options);
        let asked = self.step.as_ref().is_some_and(|s| s.target.top_deck_card);
        if look.is_empty() || !(asked || picks.iter().any(|u| look.contains(u))) {
            return None;
        }
        let hand = !self.hand_offers(&picks, &[]).is_empty();
        let words = self.look_words();
        let words = if hand { format!("{words} and your hand") } else { words };
        Some(self.with_hand(PopUp {
            flow: flow_words(self.steps, from_trash(self.steps)),
            step: puts_the_rest_back(self.steps).then_some(SearchStep::Choose),
            cards: look.into_iter().map(|u| self.boxes.by_uid(u)).collect(),
            take: Some(self.take(picks)),
            ..self.window(PopUpKind::Search, &words)
        }))
    }

    /// Cards my options name that nothing on the table shows.
    fn pick(&self) -> Option<PopUp> {
        let tray = self.seen.tray.filter(|t| t.title == TRAY_CHOOSE)?;
        let picks = offered(self.seen.options);
        let what = if self.hand_offers(&picks, &tray.cards).is_empty() {
            "cards to choose from"
        } else {
            "cards to choose from, and your hand"
        };
        Some(self.with_hand(PopUp {
            cards: tray.cards.clone(),
            take: Some(self.take(picks)),
            ..self.window(PopUpKind::Pick, what)
        }))
    }
}

/// The cards of `picks` that lie in `hand` and not in `drawn`, each once, in the order offered.
fn hand_cards(picks: &[Uid], hand: &[Uid], drawn: &[Uid]) -> Vec<Uid> {
    let mut found: Vec<Uid> = Vec::new();
    for &u in picks {
        if hand.contains(&u) && !drawn.contains(&u) && !found.contains(&u) {
            found.push(u);
        }
    }
    found
}

/// The action puts the cards it looked at and didn't take back on a deck, so a search has a
/// second step.
fn puts_the_rest_back(steps: &[Step]) -> bool {
    steps
        .iter()
        .any(|s| s.effect.top_deck_to_deck_bottom || s.effect.top_deck_to_deck_top)
}

/// The action's look list is made of the trash.
fn from_trash(steps: &[Step]) -> bool {
    steps.iter().any(|s| s.effect.start_top_deck_from_trash)
}

/// Where an action's picked cards come from and go, as one line: "Deck → Hand up to 1 · The rest →
/// Bottom of deck". It reads the first step that picks from the look list or a trash. `None` when
/// that step's deed or source isn't one the line has words for.
pub(crate) fn flow_words(steps: &[Step], from_trash: bool) -> Option<String> {
    let (step, slot, target) = steps.iter().find_map(|s| {
        let (slot, t) = s
            .targets
            .iter()
            .enumerate()
            .find(|(_, t)| t.target_count > 0 && (t.top_deck_card || t.trash_card))?;
        Some((s, slot, t))
    })?;
    let from = match (from_trash, target.top_deck_card) {
        (true, _) => "Trash",
        (false, true) => "Deck",
        (false, false) => return None,
    };
    let to = match Deed::of_effect(&step.effect, true)? {
        Deed::ToHand => "Hand",
        Deed::Play => "Field",
        Deed::Trash => "Trash",
        Deed::ToBottom => "Bottom of deck",
        _ => return None,
    };
    let n = target.target_count;
    let count = if step.details.full_targets_required.contains(&(slot as u8)) {
        n.to_string()
    } else {
        format!("up to {n}")
    };
    let mut line = format!("{from} → {to} {count}");
    let rest = steps.iter().find_map(|s| {
        if s.effect.top_deck_to_deck_bottom {
            Some("Bottom")
        } else if s.effect.top_deck_to_deck_top {
            Some("Top")
        } else {
            None
        }
    });
    if let Some(end) = rest {
        line.push_str(&format!(" · The rest → {end} of deck"));
    }
    Some(line)
}

#[cfg(test)]
mod tests {
    use optcg_cards::v3::{Details, Effect, Step, Target};

    use super::{flow_words, hand_cards};

    /// A step that picks `count` cards of the look list (or a trash) and does `effect` to them.
    fn pick(effect: Effect, count: u8, exact: bool) -> Step {
        Step {
            details: Details {
                full_targets_required: if exact { vec![0] } else { Vec::new() },
                ..Details::default()
            },
            targets: vec![Target {
                target_count: u16::from(count),
                top_deck_card: true,
                ..Target::default()
            }],
            effect,
            ..Step::default()
        }
    }

    fn look(n: u8) -> Step {
        Step {
            effect: Effect {
                start_top_deck: n,
                ..Effect::default()
            },
            ..Step::default()
        }
    }

    fn rest(bottom: bool) -> Step {
        Step {
            effect: Effect {
                top_deck_to_deck_bottom: bottom,
                top_deck_to_deck_top: !bottom,
                ..Effect::default()
            },
            ..Step::default()
        }
    }

    #[test]
    fn a_look_that_takes_to_hand_and_puts_the_rest_at_the_bottom() {
        let to_hand = Effect {
            send_to_hand: true,
            ..Effect::default()
        };
        let steps = [look(4), pick(to_hand, 1, false), rest(true)];
        assert_eq!(
            flow_words(&steps, false).as_deref(),
            Some("Deck → Hand up to 1 · The rest → Bottom of deck")
        );
    }

    #[test]
    fn an_exact_play_with_the_rest_on_top() {
        let play = Effect {
            deploy_character: true,
            ..Effect::default()
        };
        let steps = [look(5), pick(play, 1, true), rest(false)];
        assert_eq!(
            flow_words(&steps, false).as_deref(),
            Some("Deck → Field 1 · The rest → Top of deck")
        );
    }

    #[test]
    fn a_pick_from_the_trash_has_no_rest() {
        let to_hand = Effect {
            send_to_hand: true,
            ..Effect::default()
        };
        let steps = [pick(to_hand, 1, false)];
        assert_eq!(
            flow_words(&steps, true).as_deref(),
            Some("Trash → Hand up to 1")
        );
    }

    #[test]
    fn a_pick_that_gives_power_has_no_line() {
        let power = Effect {
            buff_power: 1000,
            ..Effect::default()
        };
        assert_eq!(flow_words(&[look(3), pick(power, 1, false)], false), None);
    }

    #[test]
    fn a_card_offered_twice_is_taken_from_the_hand_once() {
        // Uids: 1 and 2 in hand, 3 on the table; 1 offered twice; 2 is already drawn.
        assert_eq!(hand_cards(&[1, 3, 1, 2, 1], &[1, 2], &[2]), vec![1]);
        assert_eq!(hand_cards(&[2, 1, 2], &[1, 2], &[]), vec![2, 1]);
        assert!(hand_cards(&[3, 3], &[1, 2], &[]).is_empty());
    }
}
