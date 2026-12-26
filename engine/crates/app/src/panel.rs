//! The log and Show everything's hidden lists, in the right part's panel. The log is always there
//! unless Tools are open, and is kept across redraws, so it keeps its scroll.

use bevy::prelude::*;
use bevy::ui_widgets::{
    Activate, ControlOrientation, ScrollArea, Scrollbar, ScrollbarThumb, observe,
};
use optcg_play::board::{CardBox, Hidden};
use optcg_play::log::{LogKind, LogLine, collapse_repeats, counted, simple_log, visible_log};

use crate::Play;
use crate::style::{self, Look};

/// Show everything's lists of hidden cards, over the log in the panel. They show only while Show
/// everything is on.
#[derive(Component)]
pub struct HiddenLists;

/// The most the lists take, in points at the 800-point minimum. They scroll beyond it.
const LIST_HEIGHT: f32 = 130.0;

pub(crate) fn names(cards: &[CardBox]) -> String {
    if cards.is_empty() {
        return "none".to_owned();
    }
    cards
        .iter()
        .map(|b| b.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Show everything's lists, as names, top first, in `HiddenLists`, which scrolls on its own.
pub(crate) fn hidden_cards(c: &mut ChildSpawnerCommands, hidden: &Hidden) {
    c.spawn(style::text("Hidden cards", style::BODY, style::TEXT));
    for (title, cards) in [
        ("Your deck", &hidden.my_deck),
        ("Your Life", &hidden.my_life),
        ("The AI's deck", &hidden.opp_deck),
        ("The AI's Life", &hidden.opp_life),
    ] {
        c.spawn(Node::default()).with_children(|l| {
            l.spawn(style::text(
                format!("{title} ({}, top first): {}", cards.len(), names(cards)),
                style::TINY,
                style::MUTED,
            ));
        });
    }
}

/// The lists' node: it takes the room its lists need, up to `LIST_HEIGHT`, and scrolls beyond it.
pub(crate) fn hidden_lists() -> impl Bundle {
    (
        HiddenLists,
        ScrollArea,
        Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            row_gap: px(2),
            max_height: style::tall(LIST_HEIGHT),
            overflow: Overflow::scroll_y(),
            ..default()
        },
    )
}

/// A thin vertical scrollbar for `target`. `hide_idle_scrollbars` hides it while nothing
/// overflows.
pub(crate) fn scrollbar(target: Entity) -> impl Bundle {
    bar(target, Display::Flex)
}

/// Marks a scrollbar that gives its room back while idle: `hide_idle_scrollbars` takes it out of the
/// layout (`Display::None`) instead of only hiding it.
#[derive(Component)]
pub(crate) struct GivesRoomBack;

/// A scrollbar for `target` that takes no room while nothing overflows. It starts out of the layout,
/// so the first layout measures the area at its full width: the bar comes only if the content
/// overflows there, and the narrower area it then has overflows still, so it doesn't flip back.
pub(crate) fn scrollbar_giving_room_back(target: Entity) -> impl Bundle {
    (bar(target, Display::None), GivesRoomBack)
}

fn bar(target: Entity, display: Display) -> impl Bundle {
    (
        Node {
            display,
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

/// A list that keeps its scroll across redraws, for as long as `key` stays the same: the window's
/// cards for the decision, and the trash a look is at, they are part of.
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
    mut bars: Query<(&Scrollbar, &mut Visibility, &mut Node, Has<GivesRoomBack>)>,
    areas: Query<&ComputedNode>,
) {
    for (bar, mut visibility, mut node, gives_room) in &mut bars {
        let overflows = areas
            .get(bar.target)
            .is_ok_and(|n| n.content_size().y > n.size().y + 1.0);
        if gives_room {
            let want = if overflows { Display::Flex } else { Display::None };
            if node.display != want {
                node.display = want;
            }
            continue;
        }
        let want = if overflows {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(want);
    }
}

/// The log section, kept across redraws.
#[derive(Component)]
pub struct LogSection;

/// The least height of the log, in points: its title and three lines.
pub(crate) const LOG_LEAST: f32 = 84.0;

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

pub(crate) fn spawn_log_section(p: &mut ChildSpawnerCommands) {
    p.spawn((
        LogSection,
        Node {
            flex_grow: 1.0,
            // The log keeps room for its title and three lines when a card is shown above it.
            min_height: px(LOG_LEAST),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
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
    // A saved game's line of the AI's choice begins "Bot: "; the file keeps it, the page says "AI: ".
    let text = counted(line, n);
    let text = match text.strip_prefix("Bot: ") {
        Some(rest) if line.kind == LogKind::BotChoice => format!("AI: {rest}"),
        _ => text,
    };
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

