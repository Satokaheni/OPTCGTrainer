//! The clicked card, in the right part's panel under the question. It is shown large (about 120×168
//! points at 1280×800) with its name, its power and the DON!! given to it, and its moves are
//! buttons under it, in the order **Play**, **Activate**, **Give DON!!** (with its − and +), then
//! any other move with its full words. Under them come **Read card**, what the card's symbols mean
//! and, in muted text, why it can do nothing else. A card that can attack has no **Attack**
//! button: the cards it can attack are green on the table, and a click on one attacks.
//!
//! Every face-up card can be shown, the AI's too, one without moves, and also while the AI plays or
//! in a replay. What doesn't fit scrolls inside the panel, which gives way to the log before the
//! log's last three lines do.

use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, ScrollArea, observe};
use optcg_cards::{CardIdx, CardKind};
use optcg_core::{Action, Uid};
use optcg_play::board::CardBox;
use optcg_play::options::OptionView;

use crate::board_ui::Draw;
use crate::buttons::{OptionCard, plays};
use crate::card::{SpotCard, Status, status_lines};
use crate::style::{self, Look};
use crate::{Play, Pointed, UiCommand};

/// The panel of the clicked card. It is drawn only while a card is selected or shown.
#[derive(Component)]
pub struct CardPanel {
    pub uid: Option<Uid>,
    pub card: CardIdx,
}

/// The shown card's name in the panel, wrapped inside the room the picture leaves.
#[derive(Component)]
pub struct PanelName;

/// The shown card's picture.
#[derive(Component)]
pub struct PanelPicture;

/// The DON!! count picker in the panel, in place of its "Give 1 DON!!" button: − and + around one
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

/// The card the panel shows: the selected card's box, the box of the card shown without a uid,
/// or the card whose effect resolves.
fn shown_box<'a>(d: &Draw<'a>) -> Option<(&'a CardBox, Option<Uid>)> {
    if let Some(uid) = d.selected {
        return d.board.find(uid).map(|b| (b, Some(uid)));
    }
    if let Some(p) = d.play.shown {
        return d
            .board
            .boxes()
            .find(|b| b.card == p.card && b.uid.is_none())
            .map(|b| (b, None));
    }
    // No card is clicked: the card whose effect resolves is shown, with nothing to press.
    d.board.resolving.as_ref().map(|b| (b, None))
}

/// The panel, with the clicked card in it, when one is.
pub(crate) fn panel(col: &mut ChildSpawnerCommands, d: &mut Draw) {
    let Some((b, uid)) = shown_box(d) else { return };
    let serial = d.buttons.serial;
    let max = d.board.me.don_active;
    let options = uid.and_then(|u| d.buttons.moves.remove(&u)).unwrap_or_default();
    let options: Vec<OptionView> = options
        .into_iter()
        .filter(|o| !matches!(o.action, Action::Attack(_)))
        .collect();
    let moves = labelled(options, b.kind);
    let why = d.why.unwrap_or_default();
    let can_ask = uid.is_some_and(|u| d.play.session.can_ask_again(u));
    let asking = uid.is_some_and(|u| d.play.session.asks_again(u));
    let statuses = Status::of(b);
    let attacks = uid.is_some_and(|u| d.attacker == Some(u));
    let read = Pointed { card: b.card, uid };
    let picture = d.small_picture(b.card);
    let (stripe, kind) = (d.face(b.card).1, b.kind);
    let (pw, ph) = ((PICTURE.0 * d.row_scale).round(), (PICTURE.1 * d.row_scale).round());
    col.spawn((
        CardPanel { uid, card: b.card },
        ScrollArea,
        Node {
            flex_shrink: 1.0,
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::all(px(PADDING)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        BorderColor::all(style::POINTED),
        BackgroundColor(style::MENU),
    ))
    .with_children(|spot| {
        spot.spawn(Node {
            column_gap: px(8),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|top| {
            let mut e = top.spawn((
                PanelPicture,
                Node {
                    width: px(pw),
                    height: px(ph),
                    flex_shrink: 0.0,
                    border_radius: BorderRadius::all(px(5)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(style::CARD_FACE),
                crate::card::read_on_right_click(read),
            ));
            match picture {
                Some(image) => {
                    e.insert(ImageNode::new(image));
                }
                None => {
                    e.with_children(|f| {
                        f.spawn((
                            Node {
                                height: px(5),
                                width: percent(100),
                                ..default()
                            },
                            BackgroundColor(stripe),
                        ));
                    });
                }
            }
            top.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..default()
            })
            .with_children(|info| {
                info.spawn((
                    PanelName,
                    style::text(b.name.clone(), style::BODY, style::TEXT),
                ));
                for line in facts(b, kind) {
                    info.spawn(style::text(line, style::SMALL, style::MUTED));
                }
                if b.don > 0 {
                    info.spawn(style::text(
                        format!("DON!! given: {}", b.don),
                        style::SMALL,
                        style::DON,
                    ));
                }
            });
        });
        spot.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            row_gap: px(4),
            ..default()
        })
        .with_children(|m| {
            for (o, words) in &moves {
                match (o.action, o.card) {
                    (Action::AttachDon(target), _) => {
                        don_picker(m, serial, o.index, target, max);
                    }
                    _ => {
                        m.spawn((style::small_button(words, Look::Plain), plays(serial, o)));
                    }
                }
            }
            if let (true, Some(uid)) = (can_ask, uid) {
                m.spawn((
                    style::small_button("Ask me again", Look::Plain),
                    observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                        out.write(UiCommand::AskAgain(uid));
                    }),
                ));
            } else if asking {
                m.spawn(style::text(ASKING, style::SMALL, style::MUTED));
            }
            if attacks {
                m.spawn(style::text(
                    "Click a green card to attack it.",
                    style::SMALL,
                    style::ACTIONABLE,
                ));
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

/// What a card's box says about it, under its name: its kind and cost, its power, its counter, and
/// whether it lies rested or was just played.
fn facts(b: &CardBox, kind: CardKind) -> Vec<String> {
    let mut lines = vec![format!(
        "{} · Cost {}",
        match kind {
            CardKind::Leader => "Leader",
            CardKind::Character => "Character",
            CardKind::Event => "Event",
            CardKind::Stage => "Stage",
        },
        b.cost
    )];
    if matches!(kind, CardKind::Leader | CardKind::Character) {
        lines.push(format!("Power {}", b.power));
    }
    if b.counter > 0 {
        lines.push(format!("Counter +{}", b.counter));
    }
    if b.rested {
        lines.push("Rested".to_owned());
    }
    if b.sick {
        lines.push("Just played".to_owned());
    }
    lines
}

/// The picture's size, in points at 1280×800, grown by the row scale.
pub(crate) const PICTURE: (f32, f32) = (120.0, 168.0);
/// The panel's inner edge, in points.
const PADDING: f32 = 6.0;

/// What the panel says once Ask me again was pressed, until the question comes.
const ASKING: &str = "It will ask at the next chance this turn.";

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

/// A card that fills the panel, or the panel, or a lit DON!! (a click on it plays a DON!! and leaves
/// the card selected, ruling R74): a click there is not a click elsewhere.
type SpotOrItsCard = Or<(With<SpotCard>, With<CardPanel>, With<crate::don::DonTarget>)>;

/// A click outside every card that fills the panel, and outside the panel, empties it.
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
    if close && (play.selected.is_some() || play.shown.is_some()) {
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
