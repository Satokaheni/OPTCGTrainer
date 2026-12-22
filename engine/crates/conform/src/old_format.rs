//! A replay of the sim's old-format cards compares at the borders, not step by step.
//!
//! The sim pays an old action's price with the pick and asks nothing about the order; the engine
//! translates the action (`optcg_cards::legacy`), pays first (CR 8-3-1) and asks. So the clicks of
//! one old effect can't be matched to the engine's questions one by one. A **span** starts at a
//! recorded decision whose effect card is an old card and ends at the first one with another
//! effect or none. Inside it:
//!
//! 1. the table at the span's first decision must be equal to the engine's, apart from what the
//!    price explains ([`before_difference`]: the card itself, the DON!! it rested, the look);
//! 2. every recorded decision is a question with the cards the sim offered and what was chosen
//!    (a card, a DON!!, a button). The engine's questions are answered by card, in whatever order
//!    they come, and **the whole offered set of each question must be the same**, a declined
//!    question included ([`run`]);
//! 3. nothing else inside the span is compared: buttons, the order of clicks, half-paid tables;
//! 4. the first decision after the span is compared as any other. D060 puts the recorded order of
//!    the trash into the engine's trash once, and D061 keeps a [Counter] boost that the sim holds
//!    in `counter_amount` until the battle is over ([`with_old_counter`]).
//!
//! The sim's [Counter] Events give the attacked card the boost by themselves, and a Cancel before
//! anything was picked costs nothing there, where the engine has paid the price of an ability: that
//! span is undone by the caller (D066).

use std::collections::BTreeSet;

use optcg_core::effects::ORDER_BASE;
use optcg_core::{Action, ButtonKind, Game, Uid};
use optcg_simfmt::{from_sim_action_with, is_don_number};
use serde_json::{Value, json};

use crate::load::RecordedMove;

/// Where a click lands, as the design sorts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Hand,
    OwnField,
    OtherField,
    LookedAt,
    Trash,
    Life,
    Other,
}

/// The recorded decisions `start..end` hold one old effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub card: i64,
    pub start: usize,
    pub end: usize,
}

/// What was chosen at a recorded decision of a span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    Card { card: Uid, place: Place },
    /// A click on a DON!! card, as the engine names it when the recorded table can say.
    Don(Option<Action>),
    /// A button, by the sim's name (`UseOnPlay`, `DrawNone`, `Cancel`, `TopDeckToTop`, ...).
    Button(String),
}

/// One recorded decision of a span: the cards the sim offered (all places) and the choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub offered: BTreeSet<Uid>,
    pub chosen: Chosen,
    /// Which old action of the card asked, from the recorder's `[optcg old]` line. A span can hold
    /// two abilities of one card: her [Trigger] and her [On Play].
    pub action: Option<u32>,
    /// "Use this?": the sim's question with the buttons Cancel and UseOnPlay and no card.
    pub asks_use: bool,
    /// How many times "Play with no effect" was pressed for this ability before this pick and ended nothing:
    /// the sim may have paid the price again with each press (D072, only when the recorded table shows it).
    pub after_no_effect: u32,
}

impl Question {
    pub fn new(offered: BTreeSet<Uid>, chosen: Chosen) -> Question {
        Question { offered, chosen, action: None, asks_use: false, after_no_effect: 0 }
    }

    /// A question the player answered with "none" or "no".
    pub fn is_decline(&self) -> bool {
        matches!(&self.chosen, Chosen::Button(b) if is_decline(b))
    }
}

fn is_decline(name: &str) -> bool {
    name == "Cancel" || name == "DrawNone" || name == "PlayWithNoEffect" || name.starts_with("Select")
}

fn uid_of(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v["uid"].as_i64())
}

/// Finds a card of the recorded table: its seat, the zone's name and the card.
fn locate(state: &Value, uid: i64) -> Option<(usize, &str, &Value)> {
    for (seat, side) in state["players"].as_array()?.iter().enumerate() {
        for (zone, v) in side.as_object()? {
            let cards: Vec<&Value> = match v {
                Value::Array(a) => a.iter().collect(),
                Value::Object(_) => vec![v],
                _ => continue,
            };
            if let Some(c) = cards.into_iter().find(|c| c["uid"].as_i64() == Some(uid)) {
                return Some((seat, zone.as_str(), c));
            }
        }
    }
    None
}

/// The uid and card id of the card whose effect the table says is resolving.
pub fn effect_card(state: &Value) -> Option<(i64, String)> {
    let uid = state["effect"]["card"].as_i64().filter(|&u| u != 0)?;
    let (_, _, card) = locate(state, uid)?;
    Some((uid, card["id"].as_str()?.to_owned()))
}

/// Every span of a recording, `is_old` saying whether a card id is an old-format card.
pub fn spans(moves: &[RecordedMove], is_old: &dyn Fn(&str) -> bool) -> Vec<Span> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < moves.len() {
        match effect_card(&moves[i].state) {
            Some((uid, id)) if is_old(&id) => {
                let mut end = i + 1;
                while end < moves.len() && moves[end].state["effect"]["card"].as_i64() == Some(uid) {
                    end += 1;
                }
                out.push(Span { card: uid, start: i, end });
                i = end;
            }
            _ => i += 1,
        }
    }
    out
}

/// Where the recorded click on `uid` lands, in the table that was in front of the click. The bridge
/// writes `shown` as cards (`{"uid": .., "id": ..}`); older files have numbers.
pub fn recorded_place(state: &Value, actor: usize, uid: i64) -> Place {
    if state["shown"].as_array().is_some_and(|s| s.iter().any(|x| uid_of(x) == Some(uid))) {
        return Place::LookedAt;
    }
    match locate(state, uid) {
        Some((seat, "hand", _)) if seat == actor => Place::Hand,
        Some((_, "trash", _)) => Place::Trash,
        Some((_, "life", _)) => Place::Life,
        Some((seat, "leader" | "characters" | "stage", _)) => {
            if seat == actor {
                Place::OwnField
            } else {
                Place::OtherField
            }
        }
        _ => Place::Other,
    }
}

/// The recorded decisions of a span as questions, in the order they were made. A click on a DON!!
/// card is read through the table's `don_cards`, as the follow reads it.
pub fn questions(moves: &[RecordedMove], span: &Span, g: &Game) -> Vec<Question> {
    let mut out = Vec::new();
    for m in &moves[span.start..span.end] {
        let Some(chosen) = m.actions.get(m.chosen) else { continue };

        let actor = m.actor.index();
        let offered: BTreeSet<Uid> = m
            .actions
            .iter()
            .filter(|a| a["kind"] == "click")
            .filter_map(|a| a["card"].as_i64())
            .filter(|&c| !is_don_number(c))
            .filter_map(|c| Uid::try_from(c).ok())
            .collect();
        let chosen = match chosen["kind"].as_str() {
            Some("click") => {
                let Some(card) = chosen["card"].as_i64() else { continue };
                if is_don_number(card) {
                    Chosen::Don(from_sim_action_with(g, chosen, m.state.get("don_cards")).ok())
                } else if let Ok(card) = Uid::try_from(card) {
                    Chosen::Card { card, place: recorded_place(&m.state, actor, i64::from(card)) }
                } else {
                    continue;
                }
            }
            Some("button") => Chosen::Button(chosen["button"].as_str().unwrap_or_default().to_owned()),
            Some(other) => Chosen::Button(other.to_owned()),
            None => continue,
        };
        let asks_use = m.actions.iter().any(|a| a["button"] == "UseOnPlay");
        let action = m.log.iter().find_map(|l| {
            let rest = l.strip_prefix("[optcg old] ")?;
            rest.split_once(" action ")?.1.split(':').next()?.trim().parse().ok()
        });
        out.push(Question { offered, chosen, action, asks_use, after_no_effect: 0 });
    }
    // "Play with no effect" and then a card chosen for the same ability: the press ended nothing (Baby 5 on a
    // full field, pressed twice, then the Character to trash is picked). A Cancel is a question like any other.
    let spent: Vec<bool> = out
        .iter()
        .enumerate()
        .map(|(i, q)| {
            matches!(&q.chosen, Chosen::Button(b) if b == "PlayWithNoEffect")
                && out[i + 1..].iter().any(|n| paid(n) && n.action == q.action)
        })
        .collect();
    for (i, gone) in spent.iter().enumerate() {
        if *gone && let Some(n) = out[i + 1..].iter_mut().find(|n| paid(n)) {
            n.after_no_effect += 1;
        }
    }
    let mut it = spent.into_iter();
    out.retain(|_| !it.next().unwrap_or(false));
    out
}

fn paid(q: &Question) -> bool {
    matches!(q.chosen, Chosen::Card { .. } | Chosen::Don(_))
}

/// Whether a span holds a Cancel after cards were picked for the same ability: part of a price paid,
/// and the effect given up (25402). The game leaves the rules there (D065). A card with two
/// abilities in one span (her [Trigger] and her [On Play]) is told by the action of each question.
pub fn cancelled_after_paying(qs: &[Question]) -> bool {
    qs.iter().enumerate().any(|(c, q)| {
        matches!(&q.chosen, Chosen::Button(b) if b == "Cancel") && qs[..c].iter().any(|p| paid(p) && (p.action == q.action || p.action.is_none() || q.action.is_none()))
    })
}

/// Whether a span ends in a Cancel with nothing picked: free in the sim (25402), where the engine
/// has paid the price an ability pays before any pick (D066).
pub fn cancelled_for_free(qs: &[Question]) -> bool {
    !qs.iter().any(paid) && qs.iter().any(|q| matches!(&q.chosen, Chosen::Button(b) if b == "Cancel"))
}

/// Why a span could not be followed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpanError {
    /// The sim and the engine offered different cards at one question, a declined one included.
    Offered { question: usize, only_engine: Vec<Uid>, only_sim: Vec<Uid> },
    /// The engine asked for a card that no recorded click names, and it can't be left out.
    NoClick(String),
    /// Recorded picks that no engine question took.
    ClicksLeft(Vec<Uid>),
    /// Recorded clicks on DON!! cards that no engine question took.
    DonLeft(usize),
    /// Questions the sim asked and the player declined, with the cards they offered, that the engine
    /// never asked.
    Unasked(Vec<Uid>),
    /// The engine asked something that no rule here answers.
    Stuck(String),
    /// An answer was refused.
    Refused(String),
}

/// What a span took.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpanRun {
    /// Picks the engine took from recorded clicks.
    pub picks: usize,
    /// The engine asked which effect comes first (D063).
    pub order_asked: bool,
    /// Answers "yes" to a question only the engine asks: "add up to 1 DON!!" (D067).
    pub yes_to_don: usize,
    /// A [Counter] boost went to the attacked card without a click, as the sim does (D061).
    pub boost_to_attacked: bool,
    /// The engine offered a way out only, for a price it can't pay, where the sim asked nothing (D062).
    pub unpayable: usize,
}

const DONE_BUTTONS: [ButtonKind; 7] = [
    ButtonKind::SelectFriendlyTargets,
    ButtonKind::SelectEnemyCharacters,
    ButtonKind::SelectEnemyLeaders,
    ButtonKind::SelectEnemyStage,
    ButtonKind::SelectEnemyTargets,
    ButtonKind::SelectTrashTargets,
    ButtonKind::SelectTargets,
];

fn button_kind(a: &Action) -> Option<ButtonKind> {
    if let Action::Button { kind, .. } = a { Some(*kind) } else { None }
}

/// What a span is played into: the engine's game, and a way to make a move that keeps whatever the
/// caller keeps of each move (the replay's log lines and the tally of what a card was used for).
pub trait SpanEngine {
    fn game(&self) -> &Game;
    fn play(&mut self, a: &Action) -> Result<(), String>;
}

impl SpanEngine for Game {
    fn game(&self) -> &Game {
        self
    }

    fn play(&mut self, a: &Action) -> Result<(), String> {
        self.apply(a).map(|_| ()).map_err(|e| e.to_string())
    }
}

fn pick_cards(d: &optcg_core::Decision) -> Vec<Uid> {
    d.options.iter().filter_map(|a| if let Action::Pick(u) = a { Some(*u) } else { None }).filter(|&u| u < ORDER_BASE).collect()
}

fn diff(question: usize, sim: &BTreeSet<Uid>, engine: &BTreeSet<Uid>) -> Option<SpanError> {
    (sim != engine).then(|| SpanError::Offered {
        question,
        only_engine: engine.difference(sim).copied().collect(),
        only_sim: sim.difference(engine).copied().collect(),
    })
}

/// Plays the questions of a span into the engine until the effect of `source` is over. The engine
/// asks, a recorded click answers by the card it names, whatever the order, and the cards offered
/// must be the same.
pub fn run(engine: &mut dyn SpanEngine, qs: &[Question], source: Uid) -> Result<SpanRun, SpanError> {
    let mut used = vec![false; qs.len()];
    let mut out = SpanRun::default();
    let mut started = false;
    for _ in 0..400 {
        let g = engine.game();
        let d = g.decision().clone();
        let mine = g.effect().is_some_and(|e| e.card == source);
        started |= mine;
        let orders: Vec<Action> = d.options.iter().copied().filter(|a| matches!(a, Action::Pick(u) if *u >= ORDER_BASE)).collect();
        let action = if let (false, false) = (started, orders.is_empty()) {
            // The sim ran this effect first (its recording says so); with no word of the others, any order.
            out.order_asked = true;
            let first = g.action_choices().iter().position(|&c| c == source).and_then(|k| orders.iter().copied().find(|a| *a == Action::Pick(ORDER_BASE + k as Uid)));
            first.unwrap_or(orders[0])
        } else if !mine {
            break;
        } else {
            let picks = pick_cards(&d);
            let engine_action = g.effect().map(|e| u32::from(e.action));
            if let Some(i) = qs.iter().enumerate().position(|(i, q)| !used[i] && q.asks_use && q.action.is_none_or(|a| Some(a) == engine_action)) {
                // "Use this?": the engine goes straight to the price, which has the same way out.
                used[i] = true;
                if matches!(&qs[i].chosen, Chosen::Button(b) if b == "Cancel") {
                    let no = d.options.iter().copied().find(|a| button_kind(a) == Some(ButtonKind::Cancel)).ok_or_else(|| SpanError::Stuck(format!("no way out: {:?}", d.labels)))?;
                    engine.play(&no).map_err(|e| SpanError::Refused(format!("{no:?}: {e}")))?;
                }
                continue;
            }
            if g.arranging(d.actor).is_some() && let Some(a) = d.options.iter().copied().find(|a| button_kind(a) == Some(ButtonKind::FinalizeTopDeck)) {
                // A put-back lists only Finalize in the sim (the laid-out order), and nothing is compared.
                engine.play(&a).map_err(|e| SpanError::Refused(format!("{a:?}: {e}")))?;
                continue;
            }
            let engine_set: BTreeSet<Uid> = picks.iter().copied().filter(|&u| u != source).collect();
            let don_options: Vec<Action> = d.options.iter().copied().filter(|a| matches!(a, Action::PickDon(_))).collect();
            if !picks.is_empty() {
                let by_card = qs.iter().enumerate().position(|(i, q)| !used[i] && matches!(q.chosen, Chosen::Card { card, .. } if picks.contains(&card)));
                if let Some(i) = by_card {
                    let Chosen::Card { card, .. } = qs[i].chosen else { unreachable!() };
                    let sim: BTreeSet<Uid> = qs[i].offered.iter().copied().filter(|&u| u != source).collect();
                    if let Some(e) = diff(i, &sim, &engine_set) {
                        return Err(e);
                    }
                    used[i] = true;
                    out.picks += 1;
                    Action::Pick(card)
                } else if let Some(i) = qs.iter().enumerate().position(|(i, q)| {
                    !used[i] && q.is_decline() && q.offered.iter().copied().filter(|&u| u != source).collect::<BTreeSet<_>>() == engine_set
                }) {
                    used[i] = true;
                    done_button(&d.options, qs, i)?
                } else if let Some(card) = counter_target(g, &d, &picks) {
                    out.boost_to_attacked = true;
                    Action::Pick(card)
                } else if let Some(i) = qs.iter().enumerate().position(|(i, q)| !used[i] && q.is_decline()) {
                    let sim: BTreeSet<Uid> = qs[i].offered.iter().copied().filter(|&u| u != source).collect();
                    return Err(diff(i, &sim, &engine_set).unwrap_or(SpanError::NoClick(format!("{:?}", d.labels))));
                } else {
                    return Err(SpanError::NoClick(format!("{:?}", d.labels)));
                }
            } else if !don_options.is_empty() {
                let wanted = qs.iter().enumerate().find_map(|(i, q)| match (&q.chosen, used[i]) {
                    (Chosen::Don(a), false) => Some((i, *a)),
                    _ => None,
                });
                match wanted {
                    Some((i, a)) => {
                        used[i] = true;
                        a.filter(|a| don_options.contains(a)).unwrap_or(don_options[0])
                    }
                    None => don_options[0],
                }
            } else {
                answer_button(&d.options, &d.labels, qs, &mut used, &mut out)?
            }
        };
        engine.play(&action).map_err(|e| SpanError::Refused(format!("{action:?}: {e}")))?;
    }
    let left: Vec<Uid> = qs
        .iter()
        .enumerate()
        .filter(|(i, _)| !used[*i])
        .filter_map(|(_, q)| if let Chosen::Card { card, .. } = q.chosen { Some(card) } else { None })
        .collect();
    if !left.is_empty() {
        return Err(SpanError::ClicksLeft(left));
    }
    let dons = qs.iter().enumerate().filter(|(i, q)| !used[*i] && matches!(q.chosen, Chosen::Don(_))).count();
    if dons > 0 {
        return Err(SpanError::DonLeft(dons));
    }
    let unasked: Vec<Uid> = qs.iter().enumerate().filter(|(i, q)| !used[*i] && q.is_decline()).flat_map(|(_, q)| q.offered.iter().copied().filter(|&u| u != source)).collect();
    if !unasked.is_empty() {
        return Err(SpanError::Unasked(unasked));
    }
    Ok(out)
}

/// At a free Cancel the engine is at the first question after the move that started the ability: the
/// cards it offers must be the cards the sim offered with the Cancel (D066 doesn't play the span).
pub fn check_free_cancel(g: &Game, qs: &[Question], source: Uid) -> Result<(), SpanError> {
    let d = g.decision();
    let engine: BTreeSet<Uid> = pick_cards(d).into_iter().filter(|&u| u != source).collect();
    let Some((i, q)) = qs.iter().enumerate().find(|(_, q)| matches!(&q.chosen, Chosen::Button(b) if b == "Cancel")) else { return Ok(()) };
    let sim: BTreeSet<Uid> = q.offered.iter().copied().filter(|&u| u != source).collect();
    diff(i, &sim, &engine).map_or(Ok(()), Err)
}

/// The attacked card, when the engine asks who gets a [Counter] boost: the sim gives it to that
/// card without asking.
fn counter_target(g: &Game, d: &optcg_core::Decision, picks: &[Uid]) -> Option<Uid> {
    let step = g.effect_step(d.actor)?;
    let defender = g.defender()?;
    (step.effect.buff_combat_power != 0 && picks.contains(&defender)).then_some(defender)
}

/// The button that ends a question without a card: "Done choosing", or the way out.
fn done_button(options: &[Action], qs: &[Question], i: usize) -> Result<Action, SpanError> {
    let cancel = matches!(&qs[i].chosen, Chosen::Button(b) if b == "Cancel");
    let find = |f: &dyn Fn(ButtonKind) -> bool| options.iter().copied().find(|a| button_kind(a).is_some_and(f));
    let first = if cancel { find(&|k| k == ButtonKind::Cancel) } else { find(&|k| DONE_BUTTONS.contains(&k)) };
    first
        .or_else(|| find(&|k| DONE_BUTTONS.contains(&k) || k == ButtonKind::Cancel))
        .ok_or_else(|| SpanError::Stuck(format!("no button for a declined question: {options:?}")))
}

fn names(name: &str, kind: ButtonKind, label: &str) -> bool {
    label.contains(name)
        || (name == "Cancel" && kind == ButtonKind::Cancel)
        || (name == "UseOnPlay" && kind == ButtonKind::UseV3OnPlay)
        || (name == "FinalizeTopDeck" && kind == ButtonKind::FinalizeTopDeck)
        || (is_decline(name) && name != "Cancel" && DONE_BUTTONS.contains(&kind))
}

/// The button the engine's question wants, from the recorded buttons: by the sim's name or the
/// engine's kind, "none" (a Done button) when only a declined question is left, yes where only the
/// engine asks.
fn answer_button(
    options: &[Action],
    labels: &[String],
    qs: &[Question],
    used: &mut [bool],
    out: &mut SpanRun,
) -> Result<Action, SpanError> {
    for (i, q) in qs.iter().enumerate() {
        if let (false, Chosen::Button(name)) = (used[i], &q.chosen)
            && let Some(at) = options.iter().enumerate().position(|(at, a)| button_kind(a).is_some_and(|k| names(name, k, &labels[at])))
        {
            let sim: BTreeSet<Uid> = q.offered.clone();
            if q.is_decline() && !sim.is_empty() && !options.iter().any(|a| matches!(a, Action::Pick(_))) {
                return Err(SpanError::Offered { question: i, only_engine: Vec::new(), only_sim: sim.into_iter().collect() });
            }
            used[i] = true;
            return Ok(options[at]);
        }
    }
    let find = |f: &dyn Fn(ButtonKind) -> bool| options.iter().copied().find(|a| button_kind(a).is_some_and(f));
    if let Some(a) = find(&|k| k == ButtonKind::UseV3OnPlay || k == ButtonKind::FinalizeTopDeck) {
        return Ok(a);
    }
    if find(&|k| k == ButtonKind::V3Choice).is_some() {
        let yes = labels.iter().position(|l| l.contains(".1")).unwrap_or(0);
        out.yes_to_don += 1;
        return Ok(options[yes]);
    }
    if let Some(a) = find(&|k| DONE_BUTTONS.contains(&k)) {
        return Ok(a);
    }
    if let Some(a) = find(&|k| k == ButtonKind::Cancel) {
        // A price the engine can't pay: the sim doesn't ask (27640), the engine offers only the way out.
        out.unpayable += 1;
        return Ok(a);
    }
    Err(SpanError::Stuck(format!("{labels:?}")))
}

/// A table without what a span's price explains, for the comparison at its first decision: the
/// effect's own node, what is looked at, the options, the card itself (an Event sits in the hand
/// in the sim and in the trash in the engine) and the split of the DON!! between active and rested.
pub fn without_price(table: &Value, source: i64) -> Value {
    let mut out = table.clone();
    if let Some(o) = out.as_object_mut() {
        for k in ["effect", "shown", "action_choices", "don_cards"] {
            o.remove(k);
        }
    }
    if let Some(players) = out["players"].as_array_mut() {
        for side in players {
            // DON!! given to the card stays on it in the sim until the price is paid, and is back in
            // the cost area in the engine: the sum is what both agree on.
            let mut attached = 0;
            if let Some(zones) = side.as_object() {
                for v in zones.values() {
                    let cards: Vec<&Value> = match v {
                        Value::Array(a) => a.iter().collect(),
                        Value::Object(_) => vec![v],
                        _ => continue,
                    };
                    attached += cards.iter().filter(|c| c["uid"].as_i64() == Some(source)).map(|c| c["don"].as_i64().unwrap_or(0)).sum::<i64>();
                }
            }
            let (a, r) = (side["don_active"].as_i64().unwrap_or(0), side["don_rested"].as_i64().unwrap_or(0));
            if side.get("don_active").is_some() {
                side["don_active"] = json!(a + r + attached);
                side["don_rested"] = json!(0);
            }
            let Some(zones) = side.as_object_mut() else { continue };
            for v in zones.values_mut() {
                if let Value::Array(cards) = v {
                    cards.retain(|c| c["uid"].as_i64() != Some(source));
                }
            }
            if zones.get("leader").is_some_and(|l| l["uid"].as_i64() == Some(source)) {
                zones.remove("leader");
            }
        }
    }
    out
}

/// What the recorded table and the engine's still differ in at a span's first decision, once the
/// price is explained: `None` when equal.
pub fn before_difference(recorded: &Value, engine: &Value, source: i64) -> Option<crate::replay::Difference> {
    crate::replay::first_difference(&without_price(recorded, source), &without_price(engine, source))
}

/// The recorded order of each seat's trash.
pub fn recorded_trash(recorded: &Value) -> [Vec<Uid>; 2] {
    let side = |s: usize| {
        recorded["players"][s]["trash"]
            .as_array()
            .map(|a| a.iter().filter_map(|c| c["uid"].as_i64().and_then(|u| Uid::try_from(u).ok())).collect())
            .unwrap_or_default()
    };
    [side(0), side(1)]
}

/// The engine's table while a [Counter] boost of an old Event lasts: the sim keeps the boost in
/// `counter_amount` and the attacked card's power is the printed one. `None` when the recorded
/// amount isn't the engine's plus the boost the Event gave the attacked card, so another amount
/// or another card is never excused (D061).
pub fn with_old_counter(recorded: &Value, engine: &Value, defender: Uid, amount: i32) -> Option<Value> {
    let (rec, eng) = (recorded["counter_amount"].as_i64()?, engine["counter_amount"].as_i64()?);
    if amount == 0 || rec != eng + i64::from(amount) {
        return None;
    }
    let mut out = crate::differences::without_battle_boosts(engine, &[(defender, amount)]);
    out["counter_amount"] = recorded["counter_amount"].clone();
    Some(out)
}

/// Whether the recorded table after a span shows the DON!! paid again: the seat has `presses` times `price`
/// more rested DON!! than the engine, and as many fewer active. Anything else (a Cancel the sim ignored, a
/// press that cost nothing) is for the compare to judge.
pub fn paid_again(recorded_after: &Value, engine: &optcg_core::Game, seat: optcg_core::Seat, presses: u32, price: u8) -> bool {
    let side = &recorded_after["players"][seat.index()];
    let (Some(active), Some(rested)) = (side["don_active"].as_i64(), side["don_rested"].as_i64()) else { return false };
    let extra = i64::from(presses) * i64::from(price);
    let have = engine.don(seat);
    extra > 0 && rested == i64::from(have.rested) + extra && active == i64::from(have.active) - extra
}
