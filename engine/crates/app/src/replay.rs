//! The replay screen, look only (rulings R64 and R65): a saved game opened on the full table at
//! its first move and stepped through. `Play.replay` is `Some` while one is open, and nothing in
//! it plays a move or writes a file: `Play::apply` leaves the play commands alone, the driver
//! never moves the bot, and the table draws no button that acts.
//!
//! The replay bar (ruling R66) takes End turn's place at the foot of the right margin. It is not
//! part of the table the board rebuilds: it is spawned when a replay opens, lasts as long as the
//! replay does, and is laid over the margin's foot after layout, so a slider that is being
//! dragged survives the rebuilds that follow each of its moves.

use std::time::Duration;

use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::ui_widgets::{
    Activate, Slider, SliderOrientation, SliderRange, SliderStep, SliderThumb, SliderValue,
    TrackClick, ValueChange, observe,
};
use optcg_play::replay::Replay;

use crate::board_ui::{BoardRoot, MARGIN_EDGE, RightMargin, TableScale};
use crate::driver::BotSpeed;
use crate::style::{self, Look};
use crate::{Play, UiCommand};

/// A replay being watched.
pub struct Replaying {
    pub replay: Replay,
    /// The move on screen, `0..=replay.fits()`.
    pub at: usize,
    /// Moving on by itself, one move each `speed.delay()`.
    pub playing: bool,
    /// How fast it plays: Slow, Normal or Fast. Never Step.
    pub speed: BotSpeed,
    pub notice: Option<String>,
}

/// The speed a replay plays at, given the bot's last speed: Step is made Normal.
pub(crate) fn replay_speed(last: BotSpeed) -> BotSpeed {
    match last {
        BotSpeed::Step => BotSpeed::Normal,
        other => other,
    }
}

impl Replaying {
    /// A replay at its first move, paused, at the last game's speed, with Step made Normal.
    pub(crate) fn new(replay: Replay, speed: BotSpeed) -> Replaying {
        Replaying {
            replay,
            at: 0,
            playing: false,
            speed: replay_speed(speed),
            notice: None,
        }
    }

    /// The next speed the tools menu goes to: Slow, Normal, Fast, and round again.
    pub(crate) fn next_speed(&self) -> BotSpeed {
        match self.speed {
            BotSpeed::Slow => BotSpeed::Normal,
            BotSpeed::Normal => BotSpeed::Fast,
            BotSpeed::Fast | BotSpeed::Step => BotSpeed::Slow,
        }
    }
}

/// Moves a replay that plays on by one move each `speed.delay()`, and pauses it at the last move
/// it reaches.
pub(crate) fn step(
    time: Res<Time<Real>>,
    play: Option<ResMut<Play>>,
    // The game, the move and when the wait for the next one began.
    mut began: Local<Option<(u64, usize, Duration)>>,
) {
    let Some(mut play) = play else {
        *began = None;
        return;
    };
    let Some(replaying) = play.replay.as_ref().filter(|r| r.playing) else {
        *began = None;
        return;
    };
    if play.flag_open {
        // The wait starts again when the dialog closes.
        *began = None;
        return;
    }
    let now = time.elapsed();
    let key = (play.game_id(), replaying.at);
    let since = match *began {
        Some((game, at, since)) if (game, at) == key => since,
        _ => now,
    };
    *began = Some((key.0, key.1, since));
    let Some(delay) = replaying.speed.delay() else {
        return;
    };
    if now - since < delay {
        return;
    }
    let (at, fits) = (replaying.at, replaying.replay.fits());
    if at >= fits {
        play.pause();
        return;
    }
    play.go_to(at + 1);
    if at + 1 >= fits {
        play.pause();
    }
    *began = Some((key.0, at + 1, now));
}

impl Play {
    /// Whether a replay is open: the game on screen is a saved one, read-only.
    pub fn replaying(&self) -> bool {
        self.replay.is_some()
    }

    pub(crate) fn pause(&mut self) {
        if let Some(replay) = self.replay.as_mut() {
            replay.playing = false;
        }
        self.dirty = true;
    }

    /// Shows move `k` of the replay, clamped to the moves it reaches. A move empties the moves spot,
    /// the selection and the put-back order; the reader stays while its card is drawn, and a
    /// trash look closes if a window opens.
    pub(crate) fn go_to(&mut self, k: usize) {
        let Some(replaying) = self.replay.as_mut() else {
            return;
        };
        let k = k.min(replaying.replay.fits());
        if k == replaying.at {
            // No move happened: the screen stays as it is.
            return;
        }
        replaying.at = k;
        self.session = replaying.replay.at(k);
        self.selected = None;
        self.put_back = None;
        self.picked = None;
        self.forget_hidden();
        self.close_look();
        self.dirty = true;
    }

    /// Plays or pauses. Play at the last move starts again from the first.
    pub(crate) fn toggle_playing(&mut self) {
        let Some(replaying) = self.replay.as_ref() else {
            return;
        };
        if replaying.playing {
            self.pause();
            return;
        }
        if replaying.at >= replaying.replay.fits() {
            self.go_to(0);
        }
        if let Some(replaying) = self.replay.as_mut() {
            replaying.playing = true;
        }
    }
}

/// The replay bar, at the foot of the right margin while a replay is open.
#[derive(Component)]
pub struct ReplayBar;

/// The bar's slider: the move on screen, `0..=fits`.
#[derive(Component)]
pub struct ReplaySlider;

/// "k / T": the move on screen, then the file's moves.
#[derive(Component)]
pub struct MoveCounter;

/// "From move N this game was played under older rules.", when the replay stops early.
#[derive(Component)]
pub struct OlderRulesNote;

/// The bar's "Play from here", which is not drawn where the game is over.
#[derive(Component)]
pub struct PlayFromHereButton;

/// The bar's "Close": back to the list of Past games.
#[derive(Component)]
pub struct CloseReplayButton;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transport {
    First,
    Previous,
    PlayPause,
    Next,
    Last,
}

/// One of the five buttons at the top of the bar.
#[derive(Component)]
pub struct TransportButton(pub Transport);

/// The empty node of the right margin, as tall as the bar, so the margin's other parts stay
/// above the bar.
#[derive(Component)]
pub(crate) struct BarSpacer;

/// The bar's height in points when it was last laid out, which the margin's spacer takes.
#[derive(Resource, Default)]
pub(crate) struct BarHeight(pub f32);

/// The slider's height, its thumb's width and the track's thickness, in points.
const SLIDER_HEIGHT: f32 = 18.0;
const THUMB_WIDTH: f32 = 14.0;
const TRACK_THICKNESS: f32 = 4.0;
/// The room inside the bar's edge and between its parts, in points.
const BAR_PAD: f32 = 6.0;
const BAR_GAP: f32 = 5.0;

/// What the bar's foot shows, so its buttons are drawn again only when this changes and not on
/// each move: a click that began on a button must find the same button when it ends.
#[derive(Clone, PartialEq)]
struct FootKey {
    show_all: bool,
    can_play: bool,
    older: Option<String>,
    notice: Option<String>,
}

/// The parts of the bar and what each last showed. The slider, its thumb and the counter are set
/// in place; the transport row is drawn again only when play starts or stops, the foot only when
/// its key changes.
#[derive(Component)]
pub(crate) struct BarParts {
    top: Entity,
    thumb: Entity,
    slider: Entity,
    counter: Entity,
    foot: Entity,
    game: u64,
    at: Option<(usize, usize)>,
    playing: Option<bool>,
    foot_shown: Option<FootKey>,
    /// Whether a game can go on from move `at`, worked out once per move: it replays from the
    /// deal.
    can_play: Option<(usize, bool)>,
}

/// Spawns the bar when a replay is open and removes it when none is, and keeps its parts in step
/// with the replay: the slider, thumb and counter are set in place each move, the transport row
/// is drawn again when play starts or stops, and the foot when its own key changes.
pub(crate) fn sync_bar(
    mut commands: Commands,
    play: Res<Play>,
    roots: Query<Entity, With<BoardRoot>>,
    mut bars: Query<(Entity, &mut BarParts), With<ReplayBar>>,
) {
    let Some(replaying) = play.replay.as_ref() else {
        for (bar, _) in &bars {
            commands.entity(bar).despawn();
        }
        return;
    };
    let game = play.game_id();
    let mut found = None;
    for (bar, parts) in &mut bars {
        if found.is_some() || parts.game != game {
            commands.entity(bar).despawn();
        } else {
            found = Some(parts);
        }
    }
    let mut spawned = None;
    let parts = match found {
        Some(parts) => parts.into_inner(),
        None => {
            let Some(root) = roots.iter().next() else {
                return;
            };
            &mut spawned.insert(spawn_bar(&mut commands, root, game, replaying)).1
        }
    };
    let (at, fits) = (replaying.at, replaying.replay.fits());
    if parts.at != Some((at, fits)) {
        parts.at = Some((at, fits));
        let share = if fits == 0 { 0.0 } else { at as f32 / fits as f32 };
        commands
            .entity(parts.slider)
            .insert((SliderValue(at as f32), SliderRange::new(0.0, fits as f32)));
        commands
            .entity(parts.thumb)
            .entry::<Node>()
            .and_modify(move |mut node| node.left = percent(share * 100.0));
        commands
            .entity(parts.counter)
            .insert(Text::new(format!("{at} / {}", replaying.replay.moves())));
    }
    if parts.playing != Some(replaying.playing) {
        parts.playing = Some(replaying.playing);
        let playing = replaying.playing;
        commands
            .entity(parts.top)
            .despawn_related::<Children>()
            .with_children(|row| transport_row(row, playing));
    }
    let can_play = match parts.can_play {
        Some((was, can)) if was == at => can,
        _ => {
            let can = replaying.replay.can_play_from(at);
            parts.can_play = Some((at, can));
            can
        }
    };
    let key = FootKey {
        show_all: play.show_all,
        can_play,
        older: replaying.replay.older_rules(),
        notice: replaying.notice.clone(),
    };
    if parts.foot_shown.as_ref() != Some(&key) {
        commands
            .entity(parts.foot)
            .despawn_related::<Children>()
            .with_children(|f| foot_parts(f, &key));
        parts.foot_shown = Some(key);
    }
    if let Some((bar, parts)) = spawned {
        commands.entity(bar).insert(parts);
    }
}

/// The bar, hidden until it is placed, with its slider and the empty rows its parts fill.
fn spawn_bar(
    commands: &mut Commands,
    root: Entity,
    game: u64,
    replaying: &Replaying,
) -> (Entity, BarParts) {
    let (at, fits) = (replaying.at, replaying.replay.fits());
    let (mut top, mut thumb, mut slider, mut counter, mut foot) = (
        Entity::PLACEHOLDER,
        Entity::PLACEHOLDER,
        Entity::PLACEHOLDER,
        Entity::PLACEHOLDER,
        Entity::PLACEHOLDER,
    );
    let mut bar = Entity::PLACEHOLDER;
    commands.entity(root).with_children(|r| {
        bar = r
            .spawn((
            ReplayBar,
            Node {
                position_type: PositionType::Absolute,
                width: px(crate::board_ui::MARGIN_MIN),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: px(BAR_GAP),
                padding: UiRect::all(px(BAR_PAD)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(style::PANEL),
            // Over the window and its Hide bar (4).
            GlobalZIndex(5),
            Visibility::Hidden,
        ))
        .with_children(|bar| {
            top = bar
                .spawn(Node {
                    column_gap: px(3),
                    flex_shrink: 0.0,
                    ..default()
                })
                .id();
            slider = bar
                .spawn((
                    ReplaySlider,
                    Slider {
                        track_click: TrackClick::Snap,
                        orientation: SliderOrientation::Horizontal,
                    },
                    SliderValue(at as f32),
                    SliderRange::new(0.0, fits as f32),
                    SliderStep(1.0),
                    Node {
                        height: px(SLIDER_HEIGHT),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    observe(|change: On<ValueChange<f32>>, mut out: MessageWriter<UiCommand>| {
                        if change.value.is_finite() {
                            out.write(UiCommand::ReplayTo(change.value.round().max(0.0) as usize));
                        }
                    }),
                ))
                .with_children(|s| {
                    s.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            right: px(0),
                            top: px((SLIDER_HEIGHT - TRACK_THICKNESS) / 2.0),
                            height: px(TRACK_THICKNESS),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(style::BUTTON_HOVER),
                    ));
                    // The thumb travels the slider's width less its own.
                    s.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        right: px(THUMB_WIDTH),
                        top: px(0),
                        bottom: px(0),
                        ..default()
                    })
                    .with_children(|run| {
                        thumb = run
                            .spawn((
                                SliderThumb,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: percent(0),
                                    top: px(0),
                                    width: px(THUMB_WIDTH),
                                    height: px(SLIDER_HEIGHT),
                                    border_radius: BorderRadius::all(px(4)),
                                    ..default()
                                },
                                BackgroundColor(style::TEXT),
                            ))
                            .id();
                    });
                })
                .id();
            counter = bar
                .spawn((
                    MoveCounter,
                    words(style::TEXT, format!("{at} / {}", replaying.replay.moves())),
                ))
                .id();
            foot = bar
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(BAR_GAP),
                    flex_shrink: 0.0,
                    ..default()
                })
                .id();
        })
        .id();
    });
    (
        bar,
        BarParts {
            top,
            thumb,
            slider,
            counter,
            foot,
            game,
            at: None,
            playing: None,
            foot_shown: None,
            can_play: None,
        },
    )
}

/// A transport button: it fits its label, and the five share the bar's width.
fn transport_button(
    row: &mut ChildSpawnerCommands,
    which: Transport,
    label: &str,
    go: fn(&Replaying) -> Option<usize>,
) {
    let mut e = row.spawn((TransportButton(which), style::small_button(label, Look::Plain)));
    e.insert((
        Node {
            flex_grow: 1.0,
            min_width: px(0),
            padding: UiRect::axes(px(4), px(4)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        observe(
            move |_: On<Activate>, play: Res<Play>, mut out: MessageWriter<UiCommand>| {
                let Some(replaying) = play.replay.as_ref() else {
                    return;
                };
                out.write(match go(replaying) {
                    Some(k) => UiCommand::ReplayTo(k),
                    None => UiCommand::TogglePlaying,
                });
            },
        ),
    ));
}

/// `|<`, `<`, Play or Pause, `>` and `>|`. First, previous, next and last pause play.
fn transport_row(row: &mut ChildSpawnerCommands, playing: bool) {
    transport_button(row, Transport::First, "|<", |_| Some(0));
    transport_button(row, Transport::Previous, "<", |r| Some(r.at.saturating_sub(1)));
    transport_button(
        row,
        Transport::PlayPause,
        if playing { "Pause" } else { "Play" },
        |_| None,
    );
    transport_button(row, Transport::Next, ">", |r| Some(r.at + 1));
    transport_button(row, Transport::Last, ">|", |r| Some(r.replay.fits()));
}

/// Words that wrap within the bar.
fn words(color: Color, text: String) -> impl Bundle {
    (
        style::centered(text, style::SMALL, color),
        Node {
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// The note, the switch, Play from here or the words in its place, Close, and the flag notice.
fn foot_parts(f: &mut ChildSpawnerCommands, key: &FootKey) {
    if let Some(note) = &key.older {
        f.spawn((OlderRulesNote, words(style::MUTED, note.clone())));
    }
    f.spawn((
        style::small_button(
            "Show everything",
            if key.show_all { Look::Chosen } else { Look::Plain },
        ),
        observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(UiCommand::ToggleShowAll);
        }),
    ));
    if key.can_play {
        f.spawn((
            PlayFromHereButton,
            style::small_button("Play from here", Look::Plain),
            observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                out.write(UiCommand::PlayFromHere);
            }),
        ));
    } else {
        f.spawn(words(
            style::MUTED,
            "The game is over here. Step back to play on.".to_owned(),
        ));
    }
    f.spawn((
        CloseReplayButton,
        style::small_button("Close", Look::Plain),
        observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
            out.write(UiCommand::CloseReplay);
        }),
    ));
    if let Some(notice) = &key.notice {
        f.spawn(words(style::TEXT, notice.clone()));
    }
}

/// After layout: lays the bar over the foot of the right margin, as wide as the margin's
/// content and as low as its foot, where End turn goes, and tells the margin's spacer how tall it
/// is. It writes a node only when its value moved.
pub(crate) fn place_bar(
    mut bars: Query<(&mut Node, &ComputedNode, &mut Visibility), With<ReplayBar>>,
    margins: Query<(&ComputedNode, &UiGlobalTransform), With<RightMargin>>,
    roots: Query<(&ComputedNode, &UiGlobalTransform), With<BoardRoot>>,
    mut spacers: Query<&mut Node, (With<BarSpacer>, Without<ReplayBar>)>,
    scale: Res<TableScale>,
    mut height: ResMut<BarHeight>,
) {
    let (Some((margin, at)), Some((root, root_at))) = (margins.iter().next(), roots.iter().next())
    else {
        return;
    };
    let edge = |n: &ComputedNode, t: &UiGlobalTransform| {
        let (size, c) = (n.size(), t.translation);
        let k = n.inverse_scale_factor;
        (
            (c.x - size.x / 2.0) * k,
            (c.y + size.y / 2.0) * k,
            size.x * k,
        )
    };
    let (left, bottom, wide) = edge(margin, at);
    let (root_left, root_bottom, _) = edge(root, root_at);
    let inset = (MARGIN_EDGE * scale.row).round();
    let (left, width, bottom) = (
        (left - root_left + inset).round(),
        (wide - 2.0 * inset).round(),
        (root_bottom - bottom).round(),
    );
    for (mut node, computed, mut shown) in &mut bars {
        // The bar shows only on a frame whose layout already had its place: a write here takes
        // effect at the next layout, and the frame before it would draw the bar at the root's corner.
        let placed = node.left == px(left) && node.width == px(width) && node.bottom == px(bottom);
        if !placed {
            node.left = px(left);
            node.width = px(width);
            node.bottom = px(bottom);
        } else if *shown != Visibility::Inherited {
            *shown = Visibility::Inherited;
        }
        let tall = (computed.size().y * computed.inverse_scale_factor).ceil();
        if (height.0 - tall).abs() > 0.5 && tall > 0.0 {
            height.0 = tall;
        }
    }
    for mut spacer in &mut spacers {
        if spacer.height != px(height.0) {
            spacer.height = px(height.0);
        }
    }
}
