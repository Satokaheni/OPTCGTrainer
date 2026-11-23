//! The side panel: the Card section and the log, both kept across redraws. A hover swaps only
//! the Card section's contents, and the log keeps its scroll.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use bevy::ui_widgets::{
    Activate, ControlOrientation, ScrollArea, Scrollbar, ScrollbarThumb, observe,
};

use crate::art::CardArt;
use crate::card::{Status, status_lines};
use optcg_cards::CardIdx;
use optcg_core::Uid;
use optcg_play::log::{LogKind, LogLine, collapse_repeats, counted, simple_log, visible_log};

use crate::Play;
use crate::style::{self, Look};

fn line(p: &mut ChildSpawnerCommands, text: impl Into<String>, color: Color) {
    p.spawn(style::text(text, style::SMALL, color));
}

/// The panel's lasting parts: the Card section in a scroll area with a scrollbar beside it, then
/// the log over the room kept for it.
pub(crate) fn spawn_panel(
    p: &mut ChildSpawnerCommands,
    selected: Option<(CardIdx, Uid)>,
    visible: HashSet<CardIdx>,
) {
    p.spawn(Node {
        flex_grow: 1.0,
        min_height: px(0),
        column_gap: px(4),
        ..default()
    })
    .with_children(|r| {
        let upper = r
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_height: px(0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollArea,
            ))
            .with_children(|u| {
                u.spawn(card_section(selected, visible));
            })
            .id();
        r.spawn(scrollbar(upper));
    });
    log_space(p);
    spawn_log_section(p);
}

/// A thin vertical scrollbar for `target`. `hide_idle_scrollbars` hides it while nothing
/// overflows.
pub(crate) fn scrollbar(target: Entity) -> impl Bundle {
    (
        Node {
            width: px(6),
            flex_shrink: 0.0,
            ..default()
        },
        Scrollbar {
            orientation: ControlOrientation::Vertical,
            target,
            min_thumb_length: 24.0,
        },
        children![(
            BackgroundColor(style::BUTTON_HOVER),
            ScrollbarThumb {
                border_radius: BorderRadius::all(px(3)),
                border: UiRect::default(),
            },
        )],
    )
}

/// A list that keeps its scroll across redraws, for as long as `key` stays the same: the trash
/// viewer for the trash it shows, the prompt's cards for the decision they are part of.
pub trait KeepsScroll: Component {
    type Key: PartialEq + Copy + Send + Sync + 'static;
    fn key(play: &Play) -> Option<Self::Key>;
}

/// How far a list `L` is scrolled, and for which key.
#[derive(Resource)]
pub struct Kept<L: KeepsScroll>(Option<(L::Key, f32)>);

impl<L: KeepsScroll> Default for Kept<L> {
    fn default() -> Self {
        Kept(None)
    }
}

impl<L: KeepsScroll> Kept<L> {
    /// Where the list starts at this redraw: where it was, while the key is the same.
    pub(crate) fn at(&self, play: &Play) -> f32 {
        self.0
            .filter(|(key, _)| Some(*key) == L::key(play))
            .map_or(0.0, |(_, y)| y)
    }
}

/// Keeps a list's scroll, however it moved: the wheel, a swipe or the scrollbar.
pub(crate) fn remember_scroll<L: KeepsScroll>(
    lists: Query<&ScrollPosition, (With<L>, Changed<ScrollPosition>)>,
    play: Res<Play>,
    mut kept: ResMut<Kept<L>>,
) {
    if let (Some(key), Some(at)) = (L::key(&play), lists.iter().next()) {
        kept.0 = Some((key, at.y));
    }
}

/// After layout: a scrollbar shows only while its area overflows. Otherwise its thumb would fill
/// the whole track and look like a stray line.
pub(crate) fn hide_idle_scrollbars(
    mut bars: Query<(&Scrollbar, &mut Visibility)>,
    areas: Query<&ComputedNode>,
) {
    for (bar, mut visibility) in &mut bars {
        let overflows = areas
            .get(bar.target)
            .is_ok_and(|n| n.content_size().y > n.size().y + 1.0);
        let want = if overflows {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(want);
    }
}

/// The Card section, kept across redraws. It shows the last card pointed at, else the
/// selected one, with what each symbol on that box means.
#[derive(Component)]
pub struct CardSection {
    /// The selected box, which the redraw finds on the board, and its card.
    pub(crate) selected: Option<(CardIdx, Uid)>,
    /// The cards the board draws now. A hover of any other card is stale and isn't shown.
    pub(crate) visible: HashSet<CardIdx>,
    /// The symbols of each box the board draws now, by uid.
    pub(crate) statuses: HashMap<Uid, Vec<Status>>,
    /// What the section draws now, once drawn: the card and the symbols it explains.
    shown: Option<(Option<CardIdx>, Vec<Status>)>,
}

impl CardSection {
    /// The card the section shows, if any.
    pub fn shown(&self) -> Option<CardIdx> {
        self.shown.as_ref().and_then(|(card, _)| *card)
    }
}

fn card_section(selected: Option<(CardIdx, Uid)>, visible: HashSet<CardIdx>) -> impl Bundle {
    (
        CardSection {
            selected,
            visible,
            statuses: HashMap::new(),
            shown: None,
        },
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Draws the Card section again when the card it should show changes: a hover, or a selection
/// with nothing hovered. The rest of the board stays as it is.
pub fn sync_card(
    mut commands: Commands,
    play: Res<Play>,
    mut art: Option<ResMut<CardArt>>,
    mut sections: Query<(Entity, &mut CardSection)>,
) {
    for (entity, mut section) in &mut sections {
        let (card, uid) = match play.hovered.filter(|p| section.visible.contains(&p.card)) {
            Some(p) => (Some(p.card), p.uid),
            None => (
                section.selected.map(|(c, _)| c),
                section.selected.map(|(_, u)| u),
            ),
        };
        let statuses = uid
            .and_then(|u| section.statuses.get(&u))
            .cloned()
            .unwrap_or_default();
        let want = (card, statuses);
        if section.shown.as_ref() == Some(&want) {
            continue;
        }
        let picture = card.and_then(|card| {
            let id = play.session.detail(card).id;
            art.as_deref_mut()?.full(&id)
        });
        commands
            .entity(entity)
            .despawn_related::<Children>()
            .with_children(|s| card_contents(s, &play, card, &want.1, picture));
        section.shown = Some(want);
    }
}

fn card_contents(
    s: &mut ChildSpawnerCommands,
    play: &Play,
    card: Option<CardIdx>,
    statuses: &[Status],
    picture: Option<Handle<Image>>,
) {
    s.spawn(style::text("Card", style::HEADING, style::TEXT));
    let Some(card) = card else {
        line(s, "Point at a card to read it.", style::MUTED);
        return;
    };
    let detail = play.session.detail(card);
    s.spawn(Node {
        column_gap: px(10),
        ..default()
    })
    .with_children(|r| {
        if let Some(picture) = picture {
            r.spawn((
                ImageNode::new(picture),
                Node {
                    width: px(132),
                    height: px(184),
                    flex_shrink: 0.0,
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
            ));
        }
        r.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            flex_shrink: 1.0,
            ..default()
        })
        .with_children(|t| {
            t.spawn(style::text(detail.name.clone(), style::BODY, style::TEXT));
            line(t, format!("{} · {}", detail.kind, detail.id), style::MUTED);
            let mut numbers = vec![format!("Cost {}", detail.cost)];
            if detail.power > 0 {
                numbers.push(format!("Power {}", detail.power));
            }
            if detail.counter > 0 {
                numbers.push(format!("Counter +{}", detail.counter));
            }
            line(t, numbers.join(" · "), style::TEXT);
            line(t, detail.colors.join(" / "), style::MUTED);
            if !detail.types.is_empty() {
                line(t, detail.types.join(" / "), style::MUTED);
            }
        });
    });
    status_lines(s, statuses);
    if !detail.effect.is_empty() {
        line(s, detail.effect.clone(), style::TEXT);
    }
    if !detail.trigger.is_empty() {
        line(s, format!("[Trigger] {}", detail.trigger), style::TEXT);
    }
}

/// The log's share of the panel's height, in percent.
const LOG_HEIGHT: f32 = 46.0;

/// The room the log takes at the bottom of the panel. The log itself is placed over it.
fn log_space(p: &mut ChildSpawnerCommands) {
    p.spawn(Node {
        height: percent(LOG_HEIGHT),
        flex_shrink: 0.0,
        ..default()
    });
}

/// The log section, kept across redraws.
#[derive(Component)]
pub struct LogSection;

/// The scrolling list of log lines.
#[derive(Component, Default)]
pub struct LogList {
    shown: Option<Shown>,
    /// Whether the list keeps the newest line in view. Off once Zach scrolls up.
    pub follow: bool,
}

/// What a log list draws now: which game, its log's length, the show-everything and Simple
/// switches, and how many entries that made, the last of which may still grow.
struct Shown {
    game: u64,
    len: usize,
    show_all: bool,
    simple: bool,
    entries: usize,
    last: Option<Entity>,
}

#[derive(Component)]
pub struct JumpButton;

/// One drawn line of the log.
#[derive(Component)]
pub struct LogLineNode;

fn spawn_log_section(p: &mut ChildSpawnerCommands) {
    p.spawn((
        LogSection,
        Node {
            // Out of the panel's flow, so a change above it (a hover) never lays the
            // log's lines out again: that pass cost about 13 ms a frame mid-game.
            position_type: PositionType::Absolute,
            left: px(8),
            right: px(8),
            bottom: px(8),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            height: percent(LOG_HEIGHT),
            ..default()
        },
    ))
    .with_children(|s| {
        s.spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|h| {
            h.spawn(style::text("Log", style::HEADING, style::TEXT));
            h.spawn((
                JumpButton,
                Node {
                    display: Display::None,
                    ..default()
                },
            ))
            .with_children(|j| {
                j.spawn((
                    style::small_button("Jump to newest", Look::Chosen),
                    observe(
                        |_: On<Activate>, mut lists: Query<(&mut LogList, &mut ScrollPosition)>| {
                            for (mut list, mut pos) in &mut lists {
                                list.follow = true;
                                pos.y = f32::MAX;
                            }
                        },
                    ),
                ));
            });
        });
        s.spawn((
            LogList {
                shown: None,
                follow: true,
            },
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                flex_grow: 1.0,
                min_height: px(0),
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(px(4)),
                ..default()
            },
            BackgroundColor(style::BACKGROUND),
            ScrollArea,
        ));
    });
}

/// Draws the log lines the screen may show: `visible_log`, and in Simple `simple_log` of it
/// with repeats shown once and counted. New lines are added at the end (the last entry is drawn
/// again, as its count may have grown); a switch or a new game draws the list again. The log
/// itself keeps every line.
pub fn sync_log(
    mut commands: Commands,
    play: Res<Play>,
    mut lists: Query<(Entity, &mut LogList, &mut ScrollPosition)>,
) {
    let log = play.session.log();
    let game = play.game_id();
    for (entity, mut list, mut pos) in &mut lists {
        let same_view = list.shown.as_ref().is_some_and(|s| {
            s.game == game
                && (s.show_all, s.simple) == (play.show_all, play.simple_log)
                && s.len <= log.len()
        });
        if same_view && list.shown.as_ref().is_some_and(|s| s.len == log.len()) {
            continue;
        }
        let visible = visible_log(log, play.show_all);
        let entries: Vec<(&LogLine, usize)> = if play.simple_log {
            collapse_repeats(simple_log(visible))
        } else {
            visible.into_iter().map(|l| (l, 1)).collect()
        };
        let from = match &list.shown {
            Some(shown) if same_view => {
                if let Some(last) = shown.last {
                    commands.entity(last).despawn();
                }
                shown.entries.saturating_sub(1)
            }
            _ => {
                commands.entity(entity).despawn_related::<Children>();
                0
            }
        };
        let mut last = None;
        commands.entity(entity).with_children(|l| {
            for &(line, n) in &entries[from..] {
                last = Some(log_line(l, line, n));
            }
        });
        list.shown = Some(Shown {
            game,
            len: log.len(),
            show_all: play.show_all,
            simple: play.simple_log,
            entries: entries.len(),
            last,
        });
        if list.follow {
            pos.y = f32::MAX;
        }
    }
}

/// Who a line is about, for its marker.
fn marker(line: &LogLine) -> Color {
    match line.kind {
        LogKind::MyChoice => style::MINE,
        LogKind::BotChoice => style::BOTS,
        LogKind::Flag => style::FLAG,
        LogKind::Result => style::SELECTED,
        LogKind::Event => {
            let t = line.text.as_str();
            if t.starts_with("Your opponent") || t.starts_with("The opposing") {
                style::BOTS
            } else if t.starts_with("You ") || t.starts_with("Your ") {
                style::MINE
            } else {
                style::MUTED
            }
        }
    }
}

fn log_line(l: &mut ChildSpawnerCommands, line: &LogLine, n: usize) -> Entity {
    let text = counted(line, n);
    if line.text.starts_with("Turn ") && line.text.contains(" began") {
        return l
            .spawn((
                LogLineNode,
                Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(6)),
                    row_gap: px(2),
                    flex_shrink: 0.0,
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn((
                    Node {
                        height: px(1),
                        ..default()
                    },
                    BackgroundColor(style::MUTED),
                ));
                t.spawn(style::text(text, style::SMALL, style::TURN));
            })
            .id();
    }
    l.spawn((
        LogLineNode,
        Node {
            column_gap: px(6),
            align_items: AlignItems::FlexStart,
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|r| {
        r.spawn((
            Node {
                width: px(6),
                height: px(6),
                margin: UiRect::top(px(5)),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(marker(line)),
        ));
        r.spawn(style::text(text, style::SMALL, style::TEXT));
    })
    .id()
}

/// After layout: a list told to follow sits at the bottom; one Zach scrolled up stays, and its
/// `Jump to newest` button shows.
pub(crate) fn follow_log(
    mut lists: Query<(&mut LogList, &mut ScrollPosition, &ComputedNode)>,
    mut jumps: Query<&mut Node, With<JumpButton>>,
) {
    for (mut list, mut pos, computed) in &mut lists {
        let max = ((computed.content_size() - computed.size()) * computed.inverse_scale_factor())
            .y
            .max(0.0);
        if pos.y > max {
            pos.y = max;
        }
        let at_bottom = pos.y >= max - 2.0;
        if list.follow != at_bottom {
            list.follow = at_bottom;
        }
        let display = if list.follow {
            Display::None
        } else {
            Display::Flex
        };
        for mut node in &mut jumps {
            if node.display != display {
                node.display = display;
            }
        }
    }
}
