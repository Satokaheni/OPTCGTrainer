//! The moves spot (ruling R72): a box in the right margin, from the top of my mat to End turn's
//! place, that shows the moves of the card Zach clicked. It is always in the same place, so a hand
//! learns where to go. From the top it holds the card's name, its moves as buttons (**Play**,
//! **Activate**, **Attack**, **Give DON!!**, then any other with its full words), **Read card**,
//! and what the card's symbols mean and, in muted text, why it can do nothing else (ruling R56).
//! It shows nothing, no frame and no fill, while no card is selected. The selected card is the
//! board's: a second click on it, a click elsewhere and Esc empty the spot, and so does any move.
//! A card with no moves has no spot: a click opens the reader. A card of the pop-up window has
//! none either.

use bevy::picking::Pickable;
use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, ScrollArea, observe};
use optcg_cards::CardKind;
use optcg_core::{Action, Uid};
use optcg_play::options::OptionView;

use crate::board_ui::Draw;
use crate::buttons::{OptionCard, plays};
use crate::card::{SpotCard, Status, status_lines};
use crate::style::{self, Look};
use crate::{Play, Pointed, UiCommand};

/// The moves spot of the card `uid`. It is drawn only while that card is selected.
#[derive(Component)]
pub struct MoveSpot {
    pub uid: Uid,
}

/// The spot's room in the margin, drawn whether or not a card is selected. It holds no frame of
/// its own and takes no click.
#[derive(Component)]
pub struct SpotArea;

/// The selected card's name in the spot, kept to one line: `fit_names` cuts it with "…" when it is
/// wider than the spot.
#[derive(Component)]
pub struct SpotName {
    full: String,
    /// How many characters of `full` the text shows.
    shown: usize,
    /// The spot's width when the name was last fitted.
    room: f32,
}

/// The DON!! count picker in the spot, in place of its "Give 1 DON!!" button: − and + around one
/// button that says "Give N DON!!" and gives that many.
#[derive(Component)]
pub struct DonPicker {
    pub target: Uid,
    pub count: u8,
    pub max: u8,
}

/// The picker's − button.
#[derive(Component)]
pub struct DonMinus;

/// The picker's + button.
#[derive(Component)]
pub struct DonPlus;

/// The picker's "Give N DON!!" button: the one button of the "Give 1 DON!!" option `index`.
#[derive(Component)]
pub struct DonGive {
    pub serial: u64,
    pub index: usize,
}

/// A move's place in the spot: Play, Activate, Attack, Give DON!!, then the rest.
fn rank(a: &Action) -> u8 {
    match a {
        Action::Deploy(_) => 0,
        Action::Activate { .. } => 1,
        Action::Attack(_) => 2,
        Action::AttachDon(_) => 3,
        _ => 4,
    }
}

/// The moves of a card of `kind`, in the spot's order, each with the words on its button. An
/// Event's [Main] reads Play. Two activations read Activate 1 and Activate 2 (Play 1 and Play 2 on
/// an Event), in the engine's order. "Give 1 DON!!" has no words here: the picker says them.
pub(crate) fn labelled(mut options: Vec<OptionView>, kind: CardKind) -> Vec<(OptionView, String)> {
    options.sort_by_key(|o| rank(&o.action));
    let activations = options
        .iter()
        .filter(|o| matches!(o.action, Action::Activate { .. }))
        .count();
    let mut seen = 0;
    options
        .into_iter()
        .map(|o| {
            let words = match o.action {
                Action::Deploy(_) => "Play".to_owned(),
                Action::Activate { .. } => {
                    seen += 1;
                    let verb = if kind == CardKind::Event { "Play" } else { "Activate" };
                    if activations > 1 {
                        format!("{verb} {seen}")
                    } else {
                        verb.to_owned()
                    }
                }
                Action::Attack(_) => "Attack".to_owned(),
                _ => o.label.clone(),
            };
            (o, words)
        })
        .collect()
}

/// The spot's area, in the lower half of the right margin above End turn's place, with the selected
/// card's frame in it. The card box that is selected has said it is drawn (`Draw.spot`): the
/// spot is drawn after every card of the mats and my hand.
pub(crate) fn area(region: &mut ChildSpawnerCommands, d: &mut Draw) {
    region
        .spawn((
            SpotArea,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|area| {
            if let Some(uid) = d.spot {
                frame(area, uid, d);
            }
        });
}

fn frame(area: &mut ChildSpawnerCommands, uid: Uid, d: &mut Draw) {
    let Some(b) = d.board.find(uid) else { return };
    let serial = d.buttons.serial;
    let max = d.board.me.don_active;
    let options = d.buttons.moves.remove(&uid).unwrap_or_default();
    let moves = labelled(options, b.kind);
    let why = d.why.unwrap_or_default();
    let can_ask = d.play.session.can_ask_again(uid);
    let asking = d.play.session.asks_again(uid);
    let statuses = Status::of(b);
    let read = Pointed {
        card: b.card,
        uid: Some(uid),
    };
    area.spawn((
        MoveSpot { uid },
        ScrollArea,
        Node {
            flex_grow: 1.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(SPOT_PADDING)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        BorderColor::all(style::SELECTED),
        BackgroundColor(style::MENU),
    ))
    .with_children(|spot| {
        spot.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                row_gap: px(4),
                ..default()
            },
        ))
        .with_children(|m| {
            m.spawn((
                SpotName {
                    full: b.name.clone(),
                    shown: b.name.chars().count(),
                    room: 0.0,
                },
                style::text(b.name.clone(), style::SMALL, style::TEXT),
                TextLayout::no_wrap(),
                Node {
                    align_self: AlignSelf::FlexStart,
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            for (o, words) in &moves {
                match o.action {
                    Action::AttachDon(target) => don_picker(m, serial, o.index, target, max),
                    _ => {
                        m.spawn((style::small_button(words, Look::Plain), plays(serial, o)));
                    }
                }
            }
            if can_ask {
                m.spawn((
                    style::small_button("Ask me again", Look::Plain),
                    observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                        out.write(UiCommand::AskAgain(uid));
                    }),
                ));
            } else if asking {
                m.spawn(style::text(ASKING, style::SMALL, style::MUTED));
            }
            m.spawn((
                style::small_button("Read card", Look::Plain),
                observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::Read(read));
                }),
            ));
            status_lines(m, &statuses);
            for line in why {
                m.spawn(style::text(line.clone(), style::SMALL, style::MUTED));
            }
        });
    });
}

/// What the spot says once Ask me again was pressed, until the question comes.
const ASKING: &str = "It will ask at the next chance this turn.";

/// The spot's inner edge, in points.
const SPOT_PADDING: f32 = 4.0;

/// The words on the picker's button.
fn give_words(count: u8) -> String {
    format!("Give {count} DON!!")
}

/// The words on the picker's button.
#[derive(Component)]
struct GiveText;

/// The DON!! count picker for "Give 1 DON!!" option `index` on `target`, from 1 to `max`, my
/// active DON!!, starting at 1: − and + around the one button, which fills the room between them
/// and says the count. − and + change it in place, without a redraw.
fn don_picker(m: &mut ChildSpawnerCommands, serial: u64, index: usize, target: Uid, max: u8) {
    m.spawn((
        DonPicker {
            target,
            count: 1,
            max,
        },
        Node {
            column_gap: px(4),
            align_items: AlignItems::Stretch,
            ..default()
        },
    ))
    .with_children(|p| {
        p.spawn((
            DonMinus,
            style::small_button("\u{2212}", Look::Plain),
            observe(change_count),
        ));
        p.spawn((
            DonGive { serial, index },
            OptionCard(Some(target)),
            Button,
            Hovered::default(),
            Look::Plain,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                padding: UiRect::axes(px(4), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor::all(style::MUTED),
            BackgroundColor(style::BUTTON),
            observe(
                move |activate: On<Activate>,
                      parents: Query<&ChildOf>,
                      pickers: Query<&DonPicker>,
                      mut out: MessageWriter<UiCommand>| {
                    let picker = parents
                        .get(activate.entity)
                        .and_then(|p| pickers.get(p.parent()));
                    if let Ok(picker) = picker {
                        out.write(UiCommand::GiveDon {
                            serial,
                            target,
                            count: picker.count,
                        });
                    }
                },
            ),
        ))
        .with_child((
            GiveText,
            style::centered(give_words(1), style::SMALL, style::TEXT),
        ));
        p.spawn((
            DonPlus,
            style::small_button("+", Look::Plain),
            observe(change_count),
        ));
    });
}

/// Moves the picker's count one down for −, one up for +, within 1 and its most, and says it on
/// the button.
fn change_count(
    activate: On<Activate>,
    minus: Query<(), With<DonMinus>>,
    parents: Query<&ChildOf>,
    mut pickers: Query<&mut DonPicker>,
    children: Query<&Children>,
    mut texts: Query<&mut Text, With<GiveText>>,
) {
    let delta: i16 = if minus.contains(activate.entity) {
        -1
    } else {
        1
    };
    let Ok(at) = parents.get(activate.entity).map(ChildOf::parent) else {
        return;
    };
    let Ok(mut picker) = pickers.get_mut(at) else {
        return;
    };
    let count = (i16::from(picker.count) + delta).clamp(1, i16::from(picker.max.max(1))) as u8;
    picker.count = count;
    for e in children.iter_descendants(at) {
        if let Ok(mut text) = texts.get_mut(e) {
            text.0 = give_words(count);
        }
    }
}

/// After layout: a name wider than the spot is cut with "…" until it fits on one line, and gets
/// letters back when the spot grows. A cut keeps fewer characters in proportion to how far the name
/// overflows, a growth keeps more in proportion to the room gained, so each ends in a few frames.
/// It runs every frame: a resize changes the spot's width and nothing else.
pub(crate) fn fit_names(
    mut names: Query<(&mut SpotName, &ComputedNode, &ChildOf, &mut Text)>,
    parents: Query<&ComputedNode>,
) {
    for (mut name, node, parent, mut text) in &mut names {
        let Ok(room) = parents.get(parent.parent()) else {
            continue;
        };
        let (have, room) = (node.size().x, room.size().x);
        if room <= 0.0 || have <= 0.0 {
            continue;
        }
        let total = name.full.chars().count();
        let kept = if have > room + 0.5 {
            ((name.shown as f32 * room / have) as usize).saturating_sub(1).clamp(1, name.shown.max(2) - 1)
        } else if room > name.room + 0.5 && name.shown < total {
            ((name.shown as f32 * room / have) as usize).clamp(name.shown, total)
        } else {
            name.shown
        };
        if name.room != room {
            name.room = room;
        }
        if kept == name.shown {
            continue;
        }
        name.shown = kept;
        text.0 = if kept >= total {
            name.full.clone()
        } else {
            let cut: String = name.full.chars().take(kept).collect();
            format!("{}\u{2026}", cut.trim_end())
        };
    }
}

/// A card that opens its spot, or the spot, or a lit DON!! (a click on it plays a DON!! and leaves
/// the card selected, ruling R74): a click there is not a click elsewhere.
type SpotOrItsCard = Or<(With<SpotCard>, With<MoveSpot>, With<crate::don::DonTarget>)>;

/// A click outside every card that opens a spot, and outside the spot, empties it.
pub(crate) fn close_on_click_elsewhere(
    mut clicks: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    inside: Query<(), SpotOrItsCard>,
    play: Res<Play>,
    mut out: MessageWriter<UiCommand>,
) {
    let mut close = false;
    for click in clicks.read() {
        if click.button == PointerButton::Primary
            && !std::iter::once(click.entity)
                .chain(parents.iter_ancestors(click.entity))
                .any(|e| inside.contains(e))
        {
            close = true;
        }
    }
    if close && play.selected.is_some() {
        out.write(UiCommand::Deselect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(index: usize, action: Action, label: &str) -> OptionView {
        OptionView {
            index,
            label: label.to_owned(),
            short: label.to_owned(),
            card: Some(7),
            action,
        }
    }

    fn words(options: Vec<OptionView>, kind: CardKind) -> Vec<String> {
        labelled(options, kind).into_iter().map(|(_, w)| w).collect()
    }

    /// Two activations stay two buttons, told apart by number, and the moves keep the spot's
    /// order whatever order the engine offers them in.
    #[test]
    fn two_activations_read_one_and_two_in_the_spots_order() {
        let activate = |choice| Action::Activate { card: 7, choice };
        let options = vec![
            option(0, Action::AttachDon(7), "Give 1 DON!!"),
            option(1, Action::Attack(7), "Attack with it"),
            option(2, activate(0), "Use the first effect"),
            option(3, activate(1), "Use the second effect"),
            option(4, Action::Pick(7), "Block with it"),
        ];
        let got = labelled(options, CardKind::Character);
        let order: Vec<usize> = got.iter().map(|(o, _)| o.index).collect();
        assert_eq!(order, vec![2, 3, 1, 0, 4]);
        let said: Vec<&str> = got.iter().map(|(_, w)| w.as_str()).collect();
        assert_eq!(said[..3], ["Activate 1", "Activate 2", "Attack"]);
        assert_eq!(said[4], "Block with it", "any other move keeps its full words");
    }

    /// An Event's two [Main] abilities are told apart by number, like a Character's activations.
    #[test]
    fn two_main_abilities_on_an_event_read_play_1_and_play_2() {
        let activate = |choice| Action::Activate { card: 7, choice };
        let options = vec![
            option(0, activate(0), "Use the first effect"),
            option(1, activate(1), "Use the second effect"),
        ];
        assert_eq!(words(options, CardKind::Event), ["Play 1", "Play 2"]);
    }

    #[test]
    fn one_activation_reads_activate_and_an_event_reads_play() {
        let activate = Action::Activate { card: 7, choice: 0 };
        let one = vec![option(0, activate, "Use its effect")];
        assert_eq!(words(one.clone(), CardKind::Character), ["Activate"]);
        assert_eq!(words(one, CardKind::Event), ["Play"]);
        let deploy = vec![option(0, Action::Deploy(7), "Play it")];
        assert_eq!(words(deploy, CardKind::Character), ["Play"]);
    }
}
