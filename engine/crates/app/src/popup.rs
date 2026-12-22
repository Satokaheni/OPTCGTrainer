//! The pop-up window (rulings R59, R60 and R61): a panel laid over the table for a search, a trash
//! pick, a pick among cards nothing on the table shows, the put-back, and a Life card's [Trigger],
//! or for looking through a trash, look only: its title, every card of it oldest first, and Close.
//! The trash look comes first: one window at a time, and a move that opens a moment closes it. It
//! holds a title with the card whose effect it is, where the cards go, the steps, the step's
//! words, the cards large, and one row of buttons. A card is taken by selecting it and pressing the
//! confirm button (ruling R39), so a misclick takes nothing. The put-back's cards are dragged into
//! the order to send, as before (rulings R22 and R35), and one button sends it. A [Trigger] shows
//! its Life card alone, large, beside its [Trigger] text, with the two buttons that answer it.
//!
//! The window lies under the tools menu's button, the turn chip and the Log button, which stay in
//! view and in reach, and inside the table, so the panels stay open beside it. It covers both
//! hands and End turn, which offer nothing during these moments. More cards than fit scroll up and
//! down beside a scrollbar and keep their place across redraws.
//!
//! **Hide** (ruling R62) tucks a moment's window into a bar at the foot of the right margin, End
//! turn's place: "Show the window" with the window's title under it. The table is then as with no
//! window, the trash piles open the trash look, which hides the bar while it is open,
//! and a click on the bar brings the window back as it was. It lasts for the decision it was
//! pressed in, and the game waits on the moment all the while.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::{Activate, ScrollArea, observe};
use optcg_play::board::{Board, CardBox};
use optcg_play::popup::{PopUp, PopUpKind, SearchStep};

use crate::board_ui::Draw;
use crate::card::{Click, Size, card};
use crate::panel::{KeepsScroll, scrollbar};
use crate::style::{self, Look};
use crate::{Play, UiCommand, Whose};

/// How far the window lies inside the table's edges, and below the buttons at the top of the
/// margins, in points at 1280×800, grown by the row scale.
pub const WINDOW_INSET: f32 = 16.0;

/// Where the window's top was last laid, in points below the table's top, so a redraw doesn't
/// move it for a frame. `place_window` keeps it.
#[derive(Resource, Default)]
pub(crate) struct WindowTop(pub f32);

/// Where the window's right edge was last laid in a replay, in points from the table's right edge:
/// the right margin's left edge, which the replay bar covers. `place_window` keeps it; it is 0
/// until a replay has been laid out.
#[derive(Resource, Default)]
pub(crate) struct WindowRight(pub f32);

/// A first guess at the window's top before any layout, in points: the table's edge and one row of
/// buttons.
const FIRST_TOP: f32 = 30.0;

/// The room around the window's parts and between them, in points at 1280×800.
const PAD: f32 = 10.0;
const GAP: f32 = 6.0;
/// The room between the cards, and around them for their outlines, which the list would cut.
const CARD_GAP: f32 = 8.0;
const EDGE: f32 = 4.0;
/// The widest the [Trigger] text beside its card runs before it wraps, in points at 1280×800.
const TRIGGER_TEXT: f32 = 340.0;

/// What the window is for: one of the moments, or a trash being looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    Moment(PopUpKind),
    Trash(Whose),
}

/// The pop-up window's panel.
#[derive(Component)]
pub struct PopUpWindow(pub Window);

/// The button that tucks a moment's window into its bar.
#[derive(Component)]
pub struct HideButton;

/// The bar a hidden moment's window leaves at the foot of the right margin: a click brings the
/// window back.
#[derive(Component)]
pub struct PopUpBar;

/// The window's title: the card whose effect it is and what it looks at.
#[derive(Component)]
pub struct PopUpTitle;

/// The line saying where the cards come from and go.
#[derive(Component)]
pub struct FlowLine;

/// The line "1 Choose → 2 Order the rest", the step being answered lit.
#[derive(Component)]
pub struct StepsLine;

/// The window's cards, which scroll up and down.
#[derive(Component)]
pub struct PopUpCards;

/// The button that takes the cards selected.
#[derive(Component)]
pub struct ConfirmButton;

/// The button that takes nothing.
#[derive(Component)]
pub struct NoneButton;

/// The button that uses a Life card's [Trigger].
#[derive(Component)]
pub struct UseTrigger;

/// The button that leaves a Life card's [Trigger] unused.
#[derive(Component)]
pub struct DontUseTrigger;

/// The cards of a moment's window, which keep their scroll apart from a look's, so a look opened
/// from under the bar leaves the window's place alone.
#[derive(Component)]
pub struct MomentCards;

/// The cards of a trash look.
#[derive(Component)]
pub struct LookCards;

impl KeepsScroll for MomentCards {
    /// The game and the decision.
    type Key = (u64, u64);

    fn key(play: &Play) -> Option<Self::Key> {
        Some((play.game_id(), play.session.serial()))
    }
}

impl KeepsScroll for LookCards {
    /// The game and the trash the look is at, so the bot's moves leave it where it was.
    type Key = (u64, Whose);

    fn key(play: &Play) -> Option<Self::Key> {
        Some((play.game_id(), play.trash?))
    }
}

/// The moment's window, while I decide it.
pub(crate) fn shown(board: &Board) -> Option<&PopUp> {
    board.popup.as_ref()
}

/// The window this board draws now (ruling R61): the trash look when one is open, else the
/// moment's, unless it is hidden (ruling R62), when its bar stands in for it.
pub(crate) fn open(play: &Play, board: &Board) -> Option<Window> {
    match (play.trash, shown(board)) {
        (Some(whose), _) => Some(Window::Trash(whose)),
        (None, Some(popup)) if !play.popup_is_hidden() => Some(Window::Moment(popup.kind)),
        (None, _) => None,
    }
}

/// The window's panel over the table, `which` for, with its parts to fill.
fn frame<'a>(table: &'a mut ChildSpawnerCommands, which: Window, d: &Draw) -> EntityCommands<'a> {
    let inset = d.row(WINDOW_INSET);
    let (pad, gap) = (d.row(PAD), d.row(GAP));
    table.spawn((
        PopUpWindow(which),
        Node {
            position_type: PositionType::Absolute,
            left: inset,
            // A replay's window stops at the right margin, under the replay bar.
            right: d.window_right.filter(|_| d.play.replaying()).map_or(inset, px),
            top: px(d.window_top.unwrap_or(FIRST_TOP + WINDOW_INSET * d.row_scale)),
            bottom: inset,
            flex_direction: FlexDirection::Column,
            row_gap: gap,
            padding: UiRect::all(pad),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(style::PANEL),
        Outline::new(px(1), px(0), style::BUTTON),
        // Over the banner (3).
        GlobalZIndex(4),
    ))
}

/// The window over the table, in `table`, if the board holds one.
pub(crate) fn window(table: &mut ChildSpawnerCommands, d: &mut Draw) {
    match open(d.play, d.board) {
        Some(Window::Trash(whose)) => trash_look(table, whose, d),
        Some(Window::Moment(_)) => moment(table, d),
        None => {}
    }
}

/// The bar of a hidden moment's window, at the foot of the right margin where End turn goes (End
/// turn is never offered while a window is up or hidden): "Show the window", and under it the
/// window's title, smaller. It is as wide as the margin's content and the title wraps inside it.
/// Returns whether it drew the bar.
pub(crate) fn bar(margin: &mut ChildSpawnerCommands, d: &Draw) -> bool {
    // A trash look is over the bar's place while it is open.
    let (Some(popup), true, None) = (shown(d.board), d.play.popup_is_hidden(), d.play.trash) else {
        return false;
    };
    margin
        .spawn((
            PopUpBar,
            style::small_button("Show the window", Look::Chosen),
            // Over the banner (3), as the window is.
            GlobalZIndex(4),
            observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                out.write(UiCommand::ShowPopUp);
            }),
        ))
        .insert(Node {
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            padding: UiRect::axes(px(8), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            justify_content: JustifyContent::Center,
            // The words take the bar's width, so the title wraps inside it.
            align_items: AlignItems::Stretch,
            ..default()
        })
        .with_child(style::centered(popup.title.clone(), style::TINY, style::TEXT));
    true
}

/// The trash of `whose`, look only: every card of it, oldest first, under its title, and Close.
fn trash_look(table: &mut ChildSpawnerCommands, whose: Whose, d: &mut Draw) {
    let (name, trash) = match whose {
        Whose::Mine => ("Your trash", &d.board.me.trash),
        Whose::Bots => ("The bot's trash", &d.board.opp.trash),
    };
    let title = format!("{name} ({}), oldest first", trash.len());
    // The window covers both piles, so the other trash has a button here.
    let (other, other_label) = match whose {
        Whose::Mine => (Whose::Bots, format!("The bot's trash ({})", d.board.opp.trash.len())),
        Whose::Bots => (Whose::Mine, format!("Your trash ({})", d.board.me.trash.len())),
    };
    frame(table, Window::Trash(whose), d).with_children(|w| {
        header(w, None, title, d, |h| {
            h.spawn((
                style::small_button(other_label, Look::Plain),
                observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::ShowTrash(Some(other)));
                }),
            ));
        });
        list(w, d, |c, d| {
            // A trash card has no uid, so it is only read.
            for b in trash {
                card(c, b, Size::PopUp, d, Click::Read);
            }
        });
        button_row(w).with_children(|row| {
            row.spawn((
                style::small_button("Close", Look::Plain),
                observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::ShowTrash(None));
                }),
            ));
        });
    });
}

/// The moment's window: its title, where the cards go, its steps, its words and cards, and its
/// buttons.
fn moment(table: &mut ChildSpawnerCommands, d: &mut Draw) {
    let Some(popup) = shown(d.board) else { return };
    frame(table, Window::Moment(popup.kind), d).with_children(|w| {
        header(w, popup.source.as_ref(), popup.title.clone(), d, |h| {
            h.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            h.spawn((
                HideButton,
                style::small_button("Hide", Look::Plain),
                observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::HidePopUp);
                }),
            ));
        });
        if let Some(flow) = &popup.flow {
            w.spawn((
                FlowLine,
                style::text(flow.clone(), style::SMALL, style::TEXT),
            ));
        }
        if let Some(step) = popup.step {
            steps(w, step);
        }
        if let Some(step) = &d.board.step {
            w.spawn(style::text(step.text.clone(), style::SMALL, style::MUTED));
            if let Some(effect) = &step.effect_text {
                w.spawn(style::text(effect.clone(), style::SMALL, style::MUTED));
            }
        }
        match popup.kind {
            PopUpKind::PutBack => put_back(w, d),
            PopUpKind::Trigger => trigger(w, popup, d),
            _ => list(w, d, |c, d| {
                for b in &popup.cards {
                    card(c, b, Size::PopUp, d, Click::Select);
                }
            }),
        }
        // A replay's window has no buttons that answer it, Hide aside.
        if !d.play.replaying() {
            buttons(w, popup, d);
        }
    });
}

/// The title, with the source card small beside it when there is one, which a click reads, and
/// whatever `after` adds after it.
fn header(
    w: &mut ChildSpawnerCommands,
    source: Option<&CardBox>,
    title: String,
    d: &mut Draw,
    after: impl FnOnce(&mut ChildSpawnerCommands),
) {
    w.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: d.row(PAD),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|h| {
        if let Some(source) = source {
            card(h, source, Size::Hand, d, Click::Read);
        }
        h.spawn((PopUpTitle, style::text(title, style::HEADING, style::TEXT)));
        after(h);
    });
}

/// "1 Choose → 2 Order the rest", the step I'm at in the text color and the other muted.
fn steps(w: &mut ChildSpawnerCommands, at: SearchStep) {
    let color = |step| if step == at { style::TEXT } else { style::MUTED };
    w.spawn((
        StepsLine,
        Node {
            column_gap: px(6),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|l| {
        l.spawn(style::text("1 Choose", style::SMALL, color(SearchStep::Choose)));
        l.spawn(style::text("→", style::SMALL, style::MUTED));
        l.spawn(style::text(
            "2 Order the rest",
            style::SMALL,
            color(SearchStep::Order),
        ));
    });
}

/// The put-back's cards at `POPUP_CARD` in the order shown, which are dragged, then its words.
fn put_back(w: &mut ChildSpawnerCommands, d: &mut Draw) {
    let Some(view) = d.board.arrange.as_ref() else {
        return;
    };
    list(w, d, |c, d| crate::arrange::cards(c, view, d));
    crate::arrange::words(w, view, d.play.replaying());
}

/// The Life card at `TRIGGER_CARD`, a click on which reads it, with its [Trigger] text beside it.
/// A card with no [Trigger] text has nothing beside it.
fn trigger(w: &mut ChildSpawnerCommands, popup: &PopUp, d: &mut Draw) {
    let Some(life) = popup.cards.first() else {
        return;
    };
    let words = d.play.session.detail(life.card).trigger;
    let (gap, widest) = (d.row(PAD * 2.0), d.row(TRIGGER_TEXT));
    w.spawn(Node {
        flex_grow: 1.0,
        min_height: px(0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: gap,
        ..default()
    })
    .with_children(|row| {
        card(row, life, Size::Trigger, d, Click::Read);
        if !words.is_empty() {
            row.spawn((
                Node {
                    max_width: widest,
                    flex_shrink: 1.0,
                    ..default()
                },
                style::text(words, style::BODY, style::TEXT),
            ));
        }
    });
}

/// The cards `fill` draws, in rows that wrap and are centered, scrolling beside a scrollbar.
fn list(
    w: &mut ChildSpawnerCommands,
    d: &mut Draw,
    fill: impl FnOnce(&mut ChildSpawnerCommands, &mut Draw),
) {
    let gap = d.row(CARD_GAP);
    let scrolled = d.popup_scroll;
    let look = d.play.trash.is_some();
    w.spawn(Node {
        flex_grow: 1.0,
        min_height: px(0),
        column_gap: px(4),
        ..default()
    })
    .with_children(|body| {
        let list = body
            .spawn((
                PopUpCards,
                ScrollArea,
                ScrollPosition(Vec2::new(0.0, scrolled)),
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    min_height: px(0),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    align_content: AlignContent::FlexStart,
                    column_gap: gap,
                    row_gap: gap,
                    padding: UiRect::all(d.row(EDGE)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|c| fill(c, d))
            .id();
        if look {
            body.commands().entity(list).insert(LookCards);
        } else {
            body.commands().entity(list).insert(MomentCards);
        }
        body.spawn(scrollbar(list));
    });
}

/// The window's row of buttons, centered, wrapping, at its foot.
fn button_row<'a>(w: &'a mut ChildSpawnerCommands) -> EntityCommands<'a> {
    w.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        column_gap: px(6),
        row_gap: px(4),
        flex_shrink: 0.0,
        ..default()
    })
}

/// The button row: the put-back's, or confirm with its count, None, then the moment's other
/// options. A [Trigger]'s two options are labelled "Use [Trigger]" and "Don't use".
fn buttons(w: &mut ChildSpawnerCommands, popup: &PopUp, d: &mut Draw) {
    let serial = d.buttons.serial;
    button_row(w).with_children(|row| {
        if let Some(view) = d.board.arrange.as_ref().filter(|_| popup.kind == PopUpKind::PutBack) {
            crate::arrange::send_button(row, view, d);
        }
        if let (Some(take), Some(picks)) = (&popup.take, &d.picks) {
            let selected = picks.selected.clone();
            let ready = picks.takes(selected.len());
            let label = format!("{} · {}/{}", take.verb, selected.len(), take.most);
            let look = if ready { Look::Chosen } else { Look::Plain };
            let mut confirm = row.spawn((ConfirmButton, style::small_button(label, look)));
            // One card of a step that takes one is the option that picks it; the cards of a step
            // that takes several go together.
            let single = match (&selected[..], &picks.many) {
                ([uid], None) => d.buttons.window_picks.get(uid).copied(),
                _ => None,
            };
            match (ready, single) {
                (true, Some(index)) => {
                    confirm.insert(observe(
                        move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                            out.write(UiCommand::Choose { serial, index });
                        },
                    ));
                }
                (true, None) => {
                    confirm.insert(observe(
                        move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                            out.write(UiCommand::ChooseMany {
                                serial,
                                picks: selected.clone(),
                            });
                        },
                    ));
                }
                (false, _) => {
                    confirm.insert(InteractionDisabled);
                }
            }
        }
        if let Some(index) = popup.take.as_ref().and_then(|t| t.none) {
            row.spawn((
                NoneButton,
                style::small_button("None", Look::Plain),
                observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::Choose { serial, index });
                }),
            ));
        }
        for o in &d.buttons.window {
            match popup.trigger {
                Some(t) if o.index == t.use_it => {
                    row.spawn((
                        UseTrigger,
                        style::small_button("Use [Trigger]", Look::Chosen),
                        crate::buttons::plays(serial, o),
                    ));
                }
                Some(t) if o.index == t.dont => {
                    row.spawn((
                        DontUseTrigger,
                        style::small_button("Don't use", Look::Plain),
                        crate::buttons::plays(serial, o),
                    ));
                }
                _ => crate::buttons::option_button(row, serial, o),
            }
        }
    });
}

/// The buttons and chips at the top of the margins, which the window lies below.
type AboveWindow = Or<(
    With<crate::tools::ToolsButton>,
    With<crate::tools::TurnChip>,
    With<crate::tools::ReplayChip>,
    With<crate::tools::NotSavedChip>,
    With<crate::panel::LogButton>,
)>;

/// After layout: puts the window's top `WINDOW_INSET` (grown by the row scale) below the lowest of
/// the tools button, the turn chip, the "Not saved" chip and the Log button, wherever they wrap to.
/// It writes the node only when the top moved.
#[allow(clippy::too_many_arguments)]
pub(crate) fn place_window(
    mut windows: Query<(&ChildOf, &mut Node), With<PopUpWindow>>,
    above: Query<(&ComputedNode, &UiGlobalTransform), AboveWindow>,
    tables: Query<(&ComputedNode, &UiGlobalTransform), Without<PopUpWindow>>,
    scale: Res<crate::board_ui::TableScale>,
    margins: Query<(&ComputedNode, &UiGlobalTransform), With<crate::board_ui::RightMargin>>,
    play: Option<Res<crate::Play>>,
    mut kept: ResMut<WindowTop>,
    mut kept_right: ResMut<WindowRight>,
) {
    let replaying = play.is_some_and(|p| p.replaying());
    let bottom = above
        .iter()
        .map(|(n, at)| (at.translation.y + n.size().y / 2.0) * n.inverse_scale_factor)
        .fold(f32::MIN, f32::max);
    for (parent, mut node) in &mut windows {
        let Ok((table, at)) = tables.get(parent.parent()) else {
            continue;
        };
        if bottom == f32::MIN {
            continue;
        }
        let table_top =
            (at.translation.y - table.size().y / 2.0) * table.inverse_scale_factor;
        let top = (bottom - table_top + (WINDOW_INSET * scale.row).round()).round();
        kept.0 = top;
        if node.top != px(top) {
            node.top = px(top);
        }
        // In a replay the window ends where the right margin begins.
        if let (true, Some((margin, margin_at))) = (replaying, margins.iter().next()) {
            let table_right = (at.translation.x + table.size().x / 2.0) * table.inverse_scale_factor;
            let margin_left =
                (margin_at.translation.x - margin.size().x / 2.0) * margin.inverse_scale_factor;
            let right = (table_right - margin_left).round();
            kept_right.0 = right;
            if node.right != px(right) {
                node.right = px(right);
            }
        }
    }
}
