//! The question the board doesn't ask again (ruling R73).
//!
//! An effect the game raised ("you may trash 1 card: ...") that I already used this turn is not
//! asked again when using it would do nothing beyond what paying its cost does. The board then
//! answers "no" for me. This module decides that, on copies of my seat's view of the game: a trial
//! on the real game would let "it changed something" tell me what is in a deck.
//!
//! The board skips only when nothing I could do from here with the effect, and with the repeats
//! that wait behind it, comes to more than plain prices: cards from my hand to my trash, my DON!!
//! rested or returned, or the card itself rested. A price that takes a card off the field, or
//! moves a card anywhere else, is something I may want, so the board asks. A price is judged
//! against the game after saying no, so what waits behind the effect counts only when the price
//! changes it.

use optcg_cards::CardIdx;
use optcg_core::effects::{ORDER_BASE, OptionalUse};
use optcg_core::keywords::has_blocker;
use optcg_core::state::{CardState, DonCounts};
use optcg_core::{Action, ButtonKind, Event, Game, Seat, Uid, ZoneKind};

/// Any seed will do, as long as the same one deals both trials of a question and every question:
/// the answer must come out the same each time the game is played again.
const TRIAL_SEED: u64 = 0x5EED_F00D_CAFE;

/// The most moves a trial tries before the board gives up and asks. The answers that put waiting
/// effects by (`Trial::settle`) are not counted: they follow from the moves tried.
const MOST_MOVES: usize = 200;

/// The most effects waiting for me that a trial puts by after one move.
const MOST_WAITING: usize = 16;

pub(crate) fn is_cancel(action: &Action) -> bool {
    matches!(
        action,
        Action::Button {
            kind: ButtonKind::Cancel,
            ..
        }
    )
}

/// Whether the decision is the order of my waiting effects: picks of effects, nothing else.
pub(crate) fn is_order(options: &[Action]) -> bool {
    !options.is_empty()
        && options
            .iter()
            .all(|o| matches!(o, Action::Pick(handle) if *handle >= ORDER_BASE))
}

/// Whether using the effect `ask` names would come to nothing beyond plain prices, however it is
/// paid and however its questions are answered, and also when the repeats that wait behind it
/// (`used` says which questions are repeats) are used after it. False when anything can't be
/// told: a decision of someone else's, a game that ends, a move the game refuses, or too many
/// moves to try.
pub(crate) fn pointless(
    game: &Game,
    me: Seat,
    ask: &OptionalUse,
    used: &dyn Fn(&OptionalUse) -> bool,
) -> bool {
    let seat = game.seat_copy(me, TRIAL_SEED);
    let mut trial = Trial {
        me,
        source: ask.source,
        used,
        tried: 0,
    };
    trial.useless(&seat, ask)
}

/// At the order my waiting effects go in: for each effect, whether it is one the board would skip
/// at its own question (`used` says it was used this turn, and the trial finds it pointless). Each
/// pick is played on a copy of my view, and the effect picked must come to its own question. `None`
/// when one isn't skipped: another effect's question, or none, doesn't count as a skip.
pub(crate) fn order_skips(
    game: &Game,
    me: Seat,
    used: &dyn Fn(&OptionalUse) -> bool,
) -> Option<Vec<OptionalUse>> {
    let sources = game.action_choices();
    let mut asks = Vec::new();
    for option in &game.decision().options {
        let Action::Pick(handle) = option else {
            return None;
        };
        let source = *sources.get(handle.checked_sub(ORDER_BASE)? as usize)?;
        let mut copy = game.seat_copy(me, TRIAL_SEED);
        copy.apply(option).ok()?;
        let ask = copy.optional_use(me).filter(|ask| ask.source == source)?;
        if !used(&ask) || !pointless(&copy, me, &ask, used) {
            return None;
        }
        asks.push(ask);
    }
    Some(asks)
}

/// Whether `option` picks a card of my hand that an option before it in `options` matches: the
/// same card in the same zone, so trying it again would leave the same table but for the number
/// of the card.
fn twin_in_hand(game: &Game, me: Seat, options: &[Action], option: &Action) -> bool {
    let in_hand = |action: &Action| match action {
        Action::Pick(uid) if *uid < ORDER_BASE => game
            .zone(me, ZoneKind::Hand)
            .iter()
            .find(|(hand, _)| hand == uid)
            .map(|&(_, card)| card),
        _ => None,
    };
    let Some(card) = in_hand(option) else {
        return false;
    };
    options
        .iter()
        .take_while(|earlier| *earlier != option)
        .any(|earlier| in_hand(earlier) == Some(card))
}

/// A step after the cost that draws, looks at a deck or puts cards back in one: such a use always
/// counts as doing something, whatever the cards turn out to be.
fn reads_a_deck(game: &Game, ask: &OptionalUse) -> bool {
    let action = &game.db().def(ask.card).actions[usize::from(ask.action)];
    action.steps[ask.cost_steps..].iter().any(|step| {
        let e = &step.effect;
        e.draw_cards > 0
            || e.start_top_deck > 0
            || e.start_top_deck_from_trash
            || e.reveal_top_deck_to_opponent
            || e.top_deck_to_deck_bottom
            || e.top_deck_to_deck_top
            || e.trash_top_deck
            || e.clean_up_top_deck
    })
}

/// Everything I can tell about the game: the cards in every zone, the state of each card in play,
/// the power, cost, counter and [Blocker] of every card I can see, and the DON!! counts.
#[derive(PartialEq)]
struct Table {
    zones: Vec<Vec<(Uid, CardIdx)>>,
    in_play: Vec<CardState>,
    seen: Vec<(Uid, i32, i8, i32, bool)>,
    don: [DonCounts; 2],
}

impl Table {
    fn of(game: &Game, me: Seat) -> Table {
        let mut zones = Vec::new();
        let mut in_play = Vec::new();
        let mut seen = Vec::new();
        for seat in Seat::BOTH {
            for kind in ZoneKind::ALL {
                let cards = game.zone(seat, kind);
                let on_table = matches!(
                    kind,
                    ZoneKind::Leader | ZoneKind::Characters | ZoneKind::Stage
                );
                for &(uid, _) in &cards {
                    if on_table {
                        in_play.push(game.card(uid).clone());
                    }
                    if game.card(uid).known[me.index()].identity {
                        let counter = if kind == ZoneKind::Hand {
                            game.hand_counter(uid)
                        } else {
                            0
                        };
                        seen.push((
                            uid,
                            game.power(uid),
                            game.cost(uid),
                            counter,
                            on_table && has_blocker(game, uid),
                        ));
                    }
                }
                zones.push(cards);
            }
        }
        Table {
            zones,
            in_play,
            seen,
            don: [game.don(Seat::P0), game.don(Seat::P1)],
        }
    }
}

/// Whether paying took only what the board may skip over, comparing the table before the price
/// with the table after it and not what the card's data says: cards from my hand to my trash, my
/// DON!! rested or returned, and the card itself rested. Anything else, whatever it is called, is
/// something.
fn plain_price(before: &Table, after: &Table, me: Seat, source: Uid) -> bool {
    let zone = |seat: Seat, kind: ZoneKind| seat.index() * ZoneKind::ALL.len() + kind.index();
    for seat in Seat::BOTH {
        for kind in ZoneKind::ALL {
            let my_hand_or_trash = seat == me && matches!(kind, ZoneKind::Hand | ZoneKind::Trash);
            let at = zone(seat, kind);
            if !my_hand_or_trash && before.zones[at] != after.zones[at] {
                return false;
            }
        }
    }
    let (hand, trash) = (zone(me, ZoneKind::Hand), zone(me, ZoneKind::Trash));
    let (hand_before, hand_after) = (&before.zones[hand], &after.zones[hand]);
    let (trash_before, trash_after) = (&before.zones[trash], &after.zones[trash]);
    let left: Vec<_> = hand_before
        .iter()
        .filter(|card| !hand_after.contains(card))
        .collect();
    if !(hand_after.iter().all(|card| hand_before.contains(card))
        && trash_before.iter().all(|card| trash_after.contains(card))
        && left.iter().all(|card| trash_after.contains(card))
        && trash_after.len() == trash_before.len() + left.len())
    {
        return false;
    }
    let (mine_before, mine_after) = (&before.don[me.index()], &after.don[me.index()]);
    if before.don[me.other().index()] != after.don[me.other().index()]
        || mine_after.active > mine_before.active
        || mine_after.deck < mine_before.deck
    {
        return false;
    }
    before.in_play.len() == after.in_play.len()
        && before.in_play.iter().zip(&after.in_play).all(|(was, now)| {
            let mut now = now.clone();
            if now.owner == me && now.don <= was.don {
                now.don = was.don;
            }
            if now.uid == source {
                now.used = was.used;
                if now.rested {
                    now.rested = was.rested;
                }
            }
            now == *was
        })
}

/// What waits for me once an effect has ended: the questions of effects it brought to me and the
/// order of several, each answered with its first option (a "no" for a question).
#[derive(Clone, PartialEq)]
enum Wait {
    Asks(Uid, u8),
    Order(Vec<Uid>),
}

/// The game when an effect has just ended, and after the effects that wait for me are put by.
#[derive(PartialEq)]
struct Outcome {
    now: Table,
    waiting: Vec<Wait>,
    settled: Table,
}

/// One question's trial: the moves tried so far, over every way of paying and answering.
struct Trial<'a> {
    me: Seat,
    source: Uid,
    used: &'a dyn Fn(&OptionalUse) -> bool,
    tried: usize,
}

fn ended(events: &[Event], source: Uid) -> bool {
    events
        .iter()
        .any(|e| matches!(e, Event::EffectEnded { uid } if *uid == source))
}

impl Trial<'_> {
    fn spend(&mut self) -> bool {
        self.tried += 1;
        self.tried <= MOST_MOVES
    }

    /// Whether the effect `ask` names, used in any way and followed by the repeats waiting behind
    /// it, does no more than its price does. The price is judged against saying no.
    fn useless(&mut self, game: &Game, ask: &OptionalUse) -> bool {
        if reads_a_deck(game, ask) {
            return false;
        }
        let outer = std::mem::replace(&mut self.source, ask.source);
        let answer = self.nothing_beyond_the_price(game, ask);
        self.source = outer;
        answer
    }

    fn nothing_beyond_the_price(&mut self, game: &Game, ask: &OptionalUse) -> bool {
        let Some(no) = self.after_no(game) else {
            return false;
        };
        if ask.cost_steps == 0 {
            return self.answers(game, &no, true);
        }
        let mut cost_only = game.clone();
        cost_only.end_effect_after(ask.cost_steps);
        self.payments(&cost_only, game, &no)
    }

    /// The game after "Don't use it", with what waits for me put by.
    fn after_no(&mut self, game: &Game) -> Option<Outcome> {
        let no = *game.decision().options.iter().find(|o| is_cancel(o))?;
        let mut game = game.clone();
        game.apply(&no).ok()?;
        self.settle(&game)
    }

    /// `game` as it is, and then with every question of an effect waiting for me answered "no" and
    /// every order answered with its first option, until something else is asked.
    fn settle(&mut self, game: &Game) -> Option<Outcome> {
        let now = Table::of(game, self.me);
        let mut game = game.clone();
        let mut waiting = Vec::new();
        let mut put_by = false;
        for _ in 0..MOST_WAITING {
            if game.outcome().is_some() || game.decision().actor != self.me {
                put_by = true;
                break;
            }
            let options = &game.decision().options;
            let option = if let Some(ask) = game.optional_use(self.me) {
                waiting.push(Wait::Asks(ask.source, ask.action));
                *options.iter().find(|o| is_cancel(o))?
            } else if is_order(options) {
                waiting.push(Wait::Order(game.action_choices()));
                options[0]
            } else {
                put_by = true;
                break;
            };
            game.apply(&option).ok()?;
        }
        if !put_by {
            return None;
        }
        let settled = Table::of(&game, self.me);
        Some(Outcome {
            now,
            waiting,
            settled,
        })
    }

    /// Whether `price` took only what the board may skip over, against what saying no left (`no`):
    /// the same effects wait for me, and the table differs by a plain price (`plain_price`).
    fn plain(&self, no: &Outcome, price: &Outcome) -> bool {
        price.waiting == no.waiting
            && plain_price(&no.settled, &price.settled, self.me, self.source)
    }

    /// `cost_only` and `whole` are the same game at the same question of the cost, the first
    /// ending its effect once the cost is paid. For every way of paying, the whole effect must
    /// leave what the cost alone leaves, and the cost must be plain against saying no (`no`). A
    /// price in steps is judged step by step: stopping after any of them, which the question of
    /// the next one allows, must be plain too, whether or not the next one can be paid. A "no" is
    /// not a way of paying.
    fn payments(&mut self, cost_only: &Game, whole: &Game, no: &Outcome) -> bool {
        let decision = whole.decision();
        if whole.outcome().is_some() || decision.actor != self.me {
            return false;
        }
        for option in decision.options.iter().filter(|o| !is_cancel(o)) {
            if twin_in_hand(whole, self.me, &decision.options, option) {
                continue;
            }
            if !self.spend() {
                return false;
            }
            let (mut paid, mut full) = (cost_only.clone(), whole.clone());
            let (Ok(paid_events), Ok(full_events)) = (paid.apply(option), full.apply(option))
            else {
                return false;
            };
            let same = if ended(&paid_events, self.source) {
                self.settle(&paid).is_some_and(|price| {
                    self.plain(no, &price) && self.finished(&full, &full_events, &price)
                })
            } else {
                self.stopping_is_plain(&paid, no) && self.payments(&paid, &full, no)
            };
            if !same {
                return false;
            }
        }
        true
    }

    /// Whether answering "no" at the next step of the price, with the steps before it paid, leaves
    /// a plain price. Nothing to judge when no one can say no there.
    fn stopping_is_plain(&mut self, paid: &Game, no: &Outcome) -> bool {
        let decision = paid.decision();
        if paid.outcome().is_some() || decision.actor != self.me {
            return true;
        }
        let Some(stop) = decision.options.iter().find(|o| is_cancel(o)) else {
            return true;
        };
        let mut stopped = paid.clone();
        stopped.apply(stop).is_ok()
            && self
                .settle(&stopped)
                .is_some_and(|out| self.plain(no, &out))
    }

    /// `game` has just played `events`: when the effect has ended it must leave what `baseline`
    /// does and what waits behind it must come to nothing either, and otherwise every answer to
    /// what it asks now must.
    fn finished(&mut self, game: &Game, events: &[Event], baseline: &Outcome) -> bool {
        if ended(events, self.source) {
            self.settle(game).is_some_and(|out| out == *baseline) && self.follow(game)
        } else {
            self.answers(game, baseline, false)
        }
    }

    fn answers(&mut self, game: &Game, baseline: &Outcome, skip_no: bool) -> bool {
        let decision = game.decision();
        if game.outcome().is_some() || decision.actor != self.me {
            return false;
        }
        for option in decision.options.iter().filter(|o| !(skip_no && is_cancel(o))) {
            if twin_in_hand(game, self.me, &decision.options, option) {
                continue;
            }
            if !self.spend() {
                return false;
            }
            let mut next = game.clone();
            let Ok(events) = next.apply(option) else {
                return false;
            };
            if !self.finished(&next, &events, baseline) {
                return false;
            }
        }
        true
    }

    /// An effect has ended in `game`, which stands where I decide next. When that is another
    /// repeat, it must come to nothing beyond its price either, from the table this use left: two
    /// uses together may do what neither does alone. At an order of waiting effects, the same for
    /// each effect that goes first.
    fn follow(&mut self, game: &Game) -> bool {
        if game.outcome().is_some() || game.decision().actor != self.me {
            return true;
        }
        if let Some(ask) = game.optional_use(self.me) {
            return !(self.used)(&ask) || self.useless(game, &ask);
        }
        let options = &game.decision().options;
        if is_order(options) {
            let mut tried = Vec::new();
            for option in options {
                let mut next = game.clone();
                if next.apply(option).is_err() {
                    return false;
                }
                if let Some(ask) = next.optional_use(self.me) {
                    let effect = (ask.card, ask.action);
                    if tried.contains(&effect) {
                        continue;
                    }
                    tried.push(effect);
                }
                if !self.spend() || !self.follow(&next) {
                    return false;
                }
            }
        }
        true
    }
}
