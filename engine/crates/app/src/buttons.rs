//! Where each of my options gets its one button (ruling R21): the banner, the moves spot, the
//! pop-up window or End turn's place.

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
    /// banner's row of buttons.
    pub prompt: Vec<OptionView>,
    pub end_turn: Option<OptionView>,
    /// Options naming a card drawn on the table or in my hand, in the moves spot while that card
    /// is selected.
    pub moves: HashMap<Uid, Vec<OptionView>>,
    /// While the pop-up window is up (ruling R59): the moment's other options, which the window's
    /// button row draws. The banner has none of them.
    pub window: Vec<OptionView>,
    /// While the window is up: for each card it holds or offers that an option picks, that option's index.
    /// The window's cards have no buttons of their own: selecting one and confirming plays it.
    pub window_picks: HashMap<Uid, usize>,
}

/// The cards on my mat (Leader, Characters, Stage) that exactly one of my options activates
/// (`Action::Activate`), with that option. A card with two such options is left out. A shot of
/// `--activate` stops where there is one.
pub(crate) fn activations(board: &Board, options: &[OptionView]) -> HashMap<Uid, OptionView> {
    let mat: HashSet<Uid> = std::iter::once(&board.me.leader)
        .chain(&board.me.characters)
        .chain(&board.me.stage)
        .filter_map(|b| b.uid)
        .collect();
    let mut found: HashMap<Uid, Vec<&OptionView>> = HashMap::new();
    for o in options {
        if let (Action::Activate { .. }, Some(uid)) = (o.action, o.card)
            && mat.contains(&uid)
        {
            found.entry(uid).or_default().push(o);
        }
    }
    found
        .into_iter()
        .filter_map(|(uid, ours)| match ours[..] {
            [only] => Some((uid, only.clone())),
            _ => None,
        })
        .collect()
}

/// The selection of a step of mine that picks cards (ruling R39), on the table or in the pop-up
/// window: its cards are picked by selecting them, and one button sends them.
pub(crate) struct Picks {
    /// The cards the step offers, in the engine's order.
    pub cards: Vec<Uid>,
    /// The most cards it takes now.
    pub most: usize,
    /// It takes exactly `most`. Otherwise it takes 1 to `most`.
    pub exact: bool,
    /// The step's words for the banner's send button, when it picks two or more cards.
    pub many: Option<ManyPicks>,
    /// The cards selected, in the order selected.
    pub selected: Vec<Uid>,
    /// The cards not selected that can be: those that fit after the ones selected, and none
    /// once the step's most are selected. A step that takes one card lets any offered card
    /// replace the one selected.
    pub selectable: HashSet<Uid>,
}

impl Picks {
    /// Whether `n` selected cards can be sent.
    pub(crate) fn takes(&self, n: usize) -> bool {
        if self.exact {
            n == self.most
        } else {
            (1..=self.most).contains(&n)
        }
    }
}

/// The button that sends the cards selected for a step that picks several (ruling R39).
#[derive(Component)]
pub struct SendPicks;

impl Buttons {
    /// No buttons while I put cards back: the window's one button sends the whole order.
    ///
    /// While the window is up, an option that picks one of its cards has no button, and the
    /// moment's other options go to the window's row, apart from the one the window draws as
    /// None. A [Trigger]'s two options are the window's, and the banner has none.
    pub(crate) fn new(board: &Board, options: Vec<OptionView>, serial: u64) -> Buttons {
        let mut buttons = Buttons {
            serial,
            ..default()
        };
        if board.arrange.is_some() {
            return buttons;
        }
        // The cards of the banner are read, never acted on: an option naming one of them, or the
        // card resolving, has its button in the banner's row.
        let drawn: HashSet<Uid> = [&board.me, &board.opp]
            .into_iter()
            .flat_map(|side| {
                std::iter::once(&side.leader)
                    .chain(&side.characters)
                    .chain(&side.stage)
                    .chain(&side.hand)
            })
            .filter_map(|b| b.uid)
            .collect();
        let window = crate::popup::shown(board);
        let none = window.and_then(|p| p.take.as_ref()?.none);
        let in_window =
            |uid: Uid| window.is_some_and(|p| p.cards.iter().any(|b| b.uid == Some(uid)));
        // A card the window's step offers is picked by selecting it, drawn in the window or on the table
        // (a "hand or trash" step offers a card of my hand, which the table shows). One drawn nowhere
        // has no card to click, so it keeps its button.
        let offered = |uid: Uid| {
            window.and_then(|p| p.take.as_ref()).is_some_and(|t| t.offered.contains(&uid))
        };
        for o in options {
            // A DON!! the board lights has its click in its pile or badge, and no button (R74).
            if matches!(o.action, Action::PickDon(_)) {
                continue;
            }
            match o.card {
                None if o.action == Action::EndTurn => buttons.end_turn = Some(o),
                Some(uid) if (in_window(uid) || (offered(uid) && drawn.contains(&uid))) && matches!(o.action, Action::Pick(_)) => {
                    buttons.window_picks.insert(uid, o.index);
                }
                Some(uid) if !in_window(uid) && drawn.contains(&uid) => buttons.moves.entry(uid).or_default().push(o),
                _ if window.is_some() => {
                    if none != Some(o.index) {
                        buttons.window.push(o);
                    }
                }
                _ => buttons.prompt.push(o),
            }
        }
        buttons
    }
}

/// What makes a button play option `index` of decision `serial`.
pub(crate) fn plays(serial: u64, o: &OptionView) -> impl Bundle {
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

/// The button that sends the cards selected for a step that picks several: "Trash 2 cards". It
/// works only with a count the step takes.
pub(crate) fn send_picks_button(p: &mut ChildSpawnerCommands, serial: u64, picks: &Picks) {
    let selected = picks.selected.clone();
    let ready = picks.takes(selected.len());
    let look = if ready { Look::Chosen } else { Look::Plain };
    let words = match &picks.many {
        Some(many) => many.button(selected.len()),
        None => format!("Choose {} cards", selected.len()),
    };
    let mut e = p.spawn((SendPicks, style::small_button(words, look)));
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

/// End turn's button, in the right margin (ruling R55).
#[derive(Component)]
pub struct EndTurnButton;

/// End turn's button, a size up from the others.
pub(crate) fn end_turn_button(p: &mut ChildSpawnerCommands, serial: u64, o: &OptionView) {
    p.spawn((
        EndTurnButton,
        style::button(&o.label, Look::Plain),
        plays(serial, o),
    ));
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

#[cfg(test)]
mod tests {
    use super::*;
    use optcg_core::Seat;
    use optcg_core::testing::Scenario;
    use optcg_play::session::Session;

    /// `--activate` stops where a card of my mat has one activation, and leaves a card with two
    /// to the spot, which numbers them.
    #[test]
    fn a_card_with_two_activations_is_left_out_of_a_shots_stop() {
        let scenario = Scenario::new(optcg_cards::testing::real_db(), ["OP09-042", "OP17-039"])
            .deck(Seat::P0, &["OP17-045"; 10])
            .deck(Seat::P1, &["OP17-045"; 10])
            .field(Seat::P0, &["P-033"])
            .don(Seat::P0, 10, 0, 0);
        let session = Session::around(scenario.build(), Seat::P0);
        let board = session.board(false);
        let mut options = session.options();
        let uid = board.me.characters[0].uid.expect("Luffy has a uid");
        let one = options
            .iter()
            .find(|o| matches!(o.action, Action::Activate { .. }) && o.card == Some(uid))
            .expect("Luffy can be activated")
            .clone();
        let alone = activations(&board, &options);
        assert_eq!(alone.get(&uid).map(|o| o.index), Some(one.index));
        options.push(OptionView {
            index: options.len(),
            ..one
        });
        assert!(!activations(&board, &options).contains_key(&uid), "two options, so none");
    }

    /// A step offers a card the window doesn't draw and the table doesn't show (a Life card, a deck
    /// card, the other seat's hand): it has no card to click, so its button stays in the window's row.
    /// Betty, who the table does show in my hand, is picked by clicking her.
    #[test]
    fn an_offered_card_nothing_draws_keeps_its_button_in_the_windows_row() {
        use optcg_core::ZoneKind;
        use optcg_core::testing::uid;
        let filler = "OP17-045";
        let g = Scenario::new(optcg_cards::testing::real_db(), ["OP17-039", "OP09-042"])
            .turn(3, Seat::P0)
            .hand(Seat::P0, &["ST35-004", "OP12-090"])
            .don(Seat::P0, 10, 0, 0)
            .life(Seat::P0, &[filler; 2])
            .life(Seat::P1, &[filler; 2])
            .trash(Seat::P0, &[filler; 4])
            .deck(Seat::P0, &[filler; 8])
            .deck(Seat::P1, &[filler; 8])
            .build();
        let koala = uid(&g, Seat::P0, ZoneKind::Hand, "ST35-004");
        let betty = uid(&g, Seat::P0, ZoneKind::Hand, "OP12-090");
        let mut session = Session::around(g, Seat::P0);
        for _ in 0..10 {
            if session.board(false).popup.and_then(|p| p.take).is_some_and(|t| t.offered.contains(&betty)) {
                break;
            }
            let options = session.options();
            let go = options
                .iter()
                .find(|o| o.card == Some(koala))
                .or_else(|| options.iter().find(|o| !o.label.starts_with("Don't") && !o.label.starts_with("End")))
                .expect("an option on the way");
            session.choose(session.serial(), go.index).expect("the option is played");
        }
        let picks_betty = session.options().into_iter().find(|o| o.action == Action::Pick(betty)).expect("an option picks Belo Betty");

        let mut board = session.board(false);
        let drawn = Buttons::new(&board, session.options(), session.serial());
        assert_eq!(drawn.window_picks.get(&betty), Some(&picks_betty.index), "drawn in my hand, she is picked by her card");

        // The window now draws her too (board-hand): take her out of it as well, so nothing draws her.
        board.me.hand.retain(|b| b.uid != Some(betty));
        if let Some(window) = board.popup.as_mut() {
            window.cards.retain(|b| b.uid != Some(betty));
        }
        let undrawn = Buttons::new(&board, session.options(), session.serial());
        assert!(!undrawn.window_picks.contains_key(&betty), "no card of hers to click");
        assert!(undrawn.window.iter().any(|o| o.index == picks_betty.index), "her button is in the window's row");
    }
}
