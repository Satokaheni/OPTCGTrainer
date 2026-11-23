//! Where each of my options gets its one button (ruling R21): beside the thing it acts on.

use std::collections::{HashMap, HashSet};

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::{Activate, observe};
use optcg_core::{Action, Uid};
use optcg_play::board::Board;
use optcg_play::options::OptionView;
use optcg_play::step::ManyPicks;

use crate::UiCommand;
use crate::card::{BoxLook, CardNode};
use crate::style::{self, Look};

#[derive(Component)]
pub struct OptionButton {
    pub serial: u64,
    pub index: usize,
}

/// The card an option button names, for the highlight while the mouse is on the button.
#[derive(Component)]
pub(crate) struct OptionCard(pub(crate) Option<Uid>);

/// My options sorted by where their buttons go. Each option is in one place, and the place that
/// draws it takes it out, so no option gets two buttons.
#[derive(Default)]
pub(crate) struct Buttons {
    pub serial: u64,
    /// Options that name no card, End turn aside, and options naming a card drawn nowhere: the
    /// prompt, under the status line.
    pub prompt: Vec<OptionView>,
    pub end_turn: Option<OptionView>,
    /// Options naming a card drawn on the table, in my hand or among the prompt's cards (ruling
    /// R52), in that card's menu.
    pub menu: HashMap<Uid, Vec<OptionView>>,
}

/// The selection of a step of mine that picks several cards (ruling R39): its cards are picked
/// by selecting them, and one button sends them.
pub(crate) struct Picks {
    pub many: ManyPicks,
    /// The cards selected, in the order selected.
    pub selected: Vec<Uid>,
    /// The cards not selected that can be: those that fit after the ones selected, and none
    /// once the step's most are selected.
    pub selectable: HashSet<Uid>,
}

/// The button that sends the cards selected for a step that picks several (ruling R39).
#[derive(Component)]
pub struct SendPicks;

impl Buttons {
    /// No buttons while I put cards back: the put-back row's one button sends the whole order.
    pub(crate) fn new(board: &Board, options: Vec<OptionView>, serial: u64) -> Buttons {
        let mut buttons = Buttons {
            serial,
            ..default()
        };
        if board.arrange.is_some() {
            return buttons;
        }
        // My options exist only while I decide, and then the tray and the card resolving are
        // among the prompt's cards.
        let drawn: HashSet<Uid> = [&board.me, &board.opp]
            .into_iter()
            .flat_map(|side| {
                std::iter::once(&side.leader)
                    .chain(&side.characters)
                    .chain(&side.stage)
                    .chain(&side.hand)
            })
            .chain(board.tray.iter().flat_map(|t| &t.cards))
            .chain(&board.resolving)
            .filter_map(|b| b.uid)
            .collect();
        for o in options {
            match o.card {
                None if o.action == Action::EndTurn => buttons.end_turn = Some(o),
                Some(uid) if drawn.contains(&uid) => buttons.menu.entry(uid).or_default().push(o),
                _ => buttons.prompt.push(o),
            }
        }
        buttons
    }
}

/// What makes a button play option `index` of decision `serial`.
fn plays(serial: u64, o: &OptionView) -> impl Bundle {
    let index = o.index;
    (
        OptionButton { serial, index },
        OptionCard(o.card),
        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(UiCommand::Choose { serial, index });
        }),
    )
}

pub(crate) fn option_button(p: &mut ChildSpawnerCommands, serial: u64, o: &OptionView) {
    p.spawn((style::small_button(&o.label, Look::Plain), plays(serial, o)));
}

/// The button that sends the selected cards: "Trash 2 cards". It works only with a count the
/// step takes.
pub(crate) fn send_picks_button(p: &mut ChildSpawnerCommands, serial: u64, picks: &Picks) {
    let selected = picks.selected.clone();
    let ready = picks.many.takes(selected.len());
    let look = if ready { Look::Chosen } else { Look::Plain };
    let mut e = p.spawn((
        SendPicks,
        style::small_button(picks.many.button(selected.len()), look),
    ));
    if ready {
        e.insert(observe(
            move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                out.write(UiCommand::ChooseMany {
                    serial,
                    picks: selected.clone(),
                });
            },
        ));
    } else {
        e.insert(InteractionDisabled);
    }
}

/// End turn's button, a size up from the others.
pub(crate) fn end_turn_button(p: &mut ChildSpawnerCommands, serial: u64, o: &OptionView) {
    p.spawn((style::button(&o.label, Look::Plain), plays(serial, o)));
}

/// The card named by the option under the mouse gets a bright outline; every other box keeps
/// its own.
pub(crate) fn paint_highlights(
    options: Query<(&OptionCard, &Hovered)>,
    mut cards: Query<(&CardNode, &BoxLook, &mut Outline)>,
) {
    let pointed = options
        .iter()
        .find(|(_, h)| h.get())
        .and_then(|(card, _)| card.0);
    for (node, look, mut outline) in &mut cards {
        let (width, color) = if pointed.is_some() && node.uid == pointed {
            (3.0, style::POINTED)
        } else {
            (look.width, look.color)
        };
        let want = Outline::new(px(width), px(1), color);
        if *outline != want {
            *outline = want;
        }
    }
}
