//! Play vs AI: the Leader of each side's deck above a dropdown, who goes first, Start game, and
//! under them Continue and Past games. The two sides mirror each other on one middle line.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_cards::CardIdx;
use optcg_play::decks::Origin;
use optcg_play::replay::PastGame;
use optcg_play::session::First;

use crate::art::CardArt;
use crate::card_grid::{self, Cell, LastClick, Role, card_h};
use crate::deck_screen::{DeckCommand, DeckFolders};
use crate::dropdown::{self, Cursor, DropdownView, ListScroll, OpenDropdown};
use crate::home::page_scale;
use crate::past_games::{PastCache, PastGames, refresh};
use crate::picks::{Pick, StartForm, name_in_a_game};
use crate::style::{self, Look};
use crate::{Library, Printed, Screen, Seeds, StartNotice, UiCommand, Whose};

pub(crate) struct VersusPlugin;

impl Plugin for VersusPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DeckCommand>()
            .init_resource::<LastClick>()
            .init_resource::<OpenDropdown>()
            .init_resource::<Cursor>()
            .init_resource::<ListScroll>()
            .init_resource::<Reading>()
            .add_systems(OnEnter(Screen::VsAi), open)
            .add_systems(OnExit(Screen::VsAi), close)
            .add_systems(
                Update,
                (
                    read_leaders,
                    keys,
                    dropdown::settle_cursor,
                    dropdown::keys,
                    dropdown::remember_scroll,
                    redraw,
                    dropdown::plain_thumbs,
                    dropdown::reveal,
                    card_grid::fill_pictures,
                )
                    .chain()
                    .run_if(in_state(Screen::VsAi)),
            )
            .add_systems(
                PreUpdate,
                dropdown::close_on_click_elsewhere
                    .after(bevy::picking::PickingSystems::Last)
                    .before(crate::commands::apply_commands)
                    .run_if(in_state(Screen::VsAi)),
            )
            .add_systems(PostUpdate, dropdown::fit_lists.after(bevy::ui::UiSystems::Layout).run_if(in_state(Screen::VsAi)));
    }
}

#[derive(Component)]
struct PageRoot;

/// Start game, when it can be pressed.
#[derive(Component)]
pub struct StartGameButton;

/// The big picture of a side's Leader, or the card back or the empty frame that stands in for it.
/// Both sides' are one size.
#[derive(Component)]
pub struct LeaderSlot(pub Whose);

/// The reader: a Leader's card read large, over the page.
#[derive(Component)]
pub struct LeaderReader(pub CardIdx);

/// The card being read.
#[derive(Resource, Default)]
struct Reading(Option<CardIdx>);

/// Starts the page's picks when there are none, and gives each visit its seed, its unfinished game
/// and the newest saved games.
#[allow(clippy::too_many_arguments)]
fn open(
    mut commands: Commands,
    library: Res<Library>,
    mut seeds: ResMut<Seeds>,
    mut cache: ResMut<PastCache>,
    mut notice: ResMut<StartNotice>,
    mut open: ResMut<OpenDropdown>,
    mut reading: ResMut<Reading>,
    form: Option<ResMut<StartForm>>,
) {
    let seed = seeds.next_seed();
    let (past, _) = refresh(&mut cache, &library.playtests_dir, &library);
    let unfinished = unfinished_of(&library, &past);
    notice.0 = None;
    open.0 = None;
    reading.0 = None;
    match form {
        Some(mut form) => {
            form.seed = seed;
            form.unfinished = unfinished;
        }
        None => {
            let newest = past.iter().find_map(|game| game.read.as_ref().ok()).map(|summary| summary.deck_names.clone());
            let mut fresh = StartForm::new(&library, newest.as_ref());
            (fresh.seed, fresh.unfinished) = (seed, unfinished);
            commands.insert_resource(fresh);
        }
    }
}

/// The newest game that isn't finished and isn't a flag's copy, with its two decks as the page shows them.
fn unfinished_of(library: &Library, past: &[PastGame]) -> Option<(std::path::PathBuf, [String; 2])> {
    let (game, summary) = past
        .iter()
        .filter_map(|game| Some((game, game.read.as_ref().ok()?)))
        .filter(|(_, s)| s.result.is_none() && !s.copied_from.as_ref().is_some_and(|c| c.flag))
        .max_by(|(a, sa), (b, sb)| (sa.started_unix, &a.path).cmp(&(sb.started_unix, &b.path)))?;
    let [mine, bots] = &summary.deck_names;
    Some((game.path.clone(), [name_in_a_game(library, mine), name_in_a_game(library, bots)]))
}

/// The page and the reader over it.
type PageParts = Or<(With<PageRoot>, With<LeaderReader>)>;

fn close(mut commands: Commands, roots: Query<Entity, PageParts>, mut notice: ResMut<StartNotice>) {
    // A failure belongs to this page: the page before doesn't show it.
    notice.0 = None;
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// Esc goes one step back: it closes the reader, then an open list, and only then the page.
fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut reading: ResMut<Reading>,
    mut open: ResMut<OpenDropdown>,
    mut screen: ResMut<NextState<Screen>>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    if reading.0.take().is_some() {
        return;
    }
    if open.0.take().is_some() {
        return;
    }
    screen.set(Screen::Start);
}

/// A right click on a Leader's picture reads the card.
fn read_leaders(mut asked: MessageReader<DeckCommand>, mut reading: ResMut<Reading>) {
    for command in asked.read() {
        if let DeckCommand::Read(card) = command {
            reading.0 = Some(*card);
        }
    }
}

/// What the page was last drawn for: a change in any of it draws it again.
#[derive(Default, PartialEq)]
struct Drawn {
    scale: f32,
    open: Option<Whose>,
    cursor: Option<usize>,
    reading: Option<CardIdx>,
}

struct Sizes {
    scale: f32,
    picture: f32,
    column: f32,
    middle: f32,
    dropdown: f32,
    gap: f32,
}

/// The sizes at `scale`, every one a whole even number of points, so that the page's middle line
/// falls on a whole point and the two sides mirror each other exactly.
fn sizes(scale: f32) -> Sizes {
    let even = |n: f32| (n * scale / 2.0).round() * 2.0;
    Sizes { scale, picture: even(200.0), column: even(300.0), middle: even(170.0), dropdown: even(48.0), gap: even(24.0) }
}

#[allow(clippy::too_many_arguments)]
fn redraw(
    mut commands: Commands,
    form: Option<Res<StartForm>>,
    notice: Res<StartNotice>,
    library: Res<Library>,
    open: Res<OpenDropdown>,
    cursor: Res<Cursor>,
    scroll: Res<ListScroll>,
    reading: Res<Reading>,
    cameras: Query<&Camera>,
    folders: Option<Res<DeckFolders>>,
    mut art: Option<ResMut<CardArt>>,
    roots: Query<Entity, PageParts>,
    mut printed: Local<Option<Printed>>,
    mut seen: Local<Drawn>,
) {
    let Some(form) = form else { return };
    let scale = page_scale(&cameras);
    let now = Drawn { scale, open: open.0, cursor: cursor.entry, reading: reading.0 };
    let moved = *seen != now;
    if !(form.is_changed() || notice.is_changed() || roots.is_empty() || moved) {
        return;
    }
    *seen = now;
    for root in &roots {
        commands.entity(root).despawn();
    }
    let z = sizes(scale);
    commands
        .spawn((
            PageRoot,
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                min_height: px(0),
                padding: UiRect::all(px(24)),
                ..default()
            },
            BackgroundColor(style::BACKGROUND),
        ))
        .with_children(|root| {
            root.spawn(Node { flex_shrink: 0.0, ..default() }).with_children(|bar| {
                bar.spawn((
                    style::button("Back", Look::Plain),
                    observe(|_: On<Activate>, mut screen: ResMut<NextState<Screen>>| screen.set(Screen::Start)),
                ));
            });
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_grow: 1.0,
                min_height: px(0),
                row_gap: px(14.0 * scale),
                ..default()
            })
            .with_children(|page| {
                page.spawn(Node { column_gap: px(z.gap), ..default() }).with_children(|sides| {
                    side_column(sides, &library, &form, &open, &cursor, &scroll, &z, Whose::Mine, art.as_deref_mut());
                    sides.spawn(Node { width: px(z.middle), justify_content: JustifyContent::Center, ..default() }).with_children(|mid| {
                        mid.spawn(style::text("vs", style::HEADING, style::MUTED));
                    });
                    side_column(sides, &library, &form, &open, &cursor, &scroll, &z, Whose::Bots, art.as_deref_mut());
                });
                page.spawn(style::text("Who goes first", style::BODY, style::TEXT));
                // One compact group: three buttons of one width, so that Coin flip is under "vs".
                page.spawn(Node { column_gap: px(12), ..default() }).with_children(|row| {
                    for (name, first) in [("You", First::Me), ("Coin flip", First::CoinFlip), ("AI", First::Bot)] {
                        let look = if form.first == first { Look::Chosen } else { Look::Plain };
                        row.spawn((
                            wide_button(name, look, 96.0),
                            observe(move |_: On<Activate>, mut form: ResMut<StartForm>| form.first = first),
                        ));
                    }
                });
                start_game(page, &library, &form, scale);
                if let Some(notice) = &notice.0 {
                    page.spawn(style::text(notice.clone(), style::BODY, style::WARNING));
                }
                page.spawn(Node { column_gap: px(14), align_items: AlignItems::Center, ..default() }).with_children(|small| {
                    if let Some((path, [mine, bots])) = form.unfinished.clone() {
                        small.spawn((
                            style::small_button(format!("Continue: {mine} vs {bots}"), Look::Plain),
                            observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                                out.write(UiCommand::Continue(path.clone()));
                            }),
                        ));
                    }
                    small.spawn((
                        style::small_button("Past games", Look::Plain),
                        observe(|_: On<Activate>, mut screen: ResMut<NextState<Screen>>, mut past: ResMut<PastGames>| {
                            past.start_over();
                            screen.set(Screen::PastGames);
                        }),
                    ));
                });
            });
        });
    if let Some(card) = reading.0 {
        if printed.is_none() {
            *printed = Some(folders.map_or_else(Printed::default, |f| Printed::load(&f.root)));
        }
        spawn_reader(&mut commands, &library, card, printed.as_ref(), art.as_deref_mut());
    }
}

/// A button of a set width, as `style::button` draws one.
fn wide_button(label: &str, look: Look, width: f32) -> impl Bundle {
    (
        Button,
        bevy::picking::hover::Hovered::default(),
        look,
        Node {
            width: px(width),
            padding: UiRect::axes(px(8), px(7)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(style::MUTED),
        BackgroundColor(style::BUTTON),
        children![(style::centered(label.to_owned(), style::BODY, style::TEXT), Pickable::IGNORE)],
    )
}

/// One side: its heading, the Leader's picture, the dropdown and what is wrong with the choice.
#[allow(clippy::too_many_arguments)]
fn side_column(
    sides: &mut ChildSpawnerCommands,
    library: &Library,
    form: &StartForm,
    open: &OpenDropdown,
    cursor: &Cursor,
    scroll: &ListScroll,
    z: &Sizes,
    side: Whose,
    mut art: Option<&mut CardArt>,
) {
    let heading = if side == Whose::Mine { "Your deck" } else { "AI deck" };
    let no_deck = side == Whose::Mine && library.decks.iter().all(|d| d.origin != Origin::Mine);
    sides
        .spawn(Node {
            width: px(z.column),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14.0 * z.scale),
            ..default()
        })
        .with_children(|col| {
            col.spawn(style::text(heading, style::HEADING, style::TEXT));
            let chosen = form.pick(side);
            col.spawn((LeaderSlot(side), Node { width: px(z.picture), height: px(card_h(z.picture)), ..default() })).with_children(|slot| {
                match chosen {
                    Some(Pick::Deck(i)) => leader_picture(slot, library, i, z.picture, art.as_deref_mut()),
                    Some(Pick::Random) => dropdown::card_back(slot, z.picture, 56.0 * z.scale),
                    None => {
                        slot.spawn((
                            Node {
                                width: px(z.picture),
                                height: px(card_h(z.picture)),
                                border: UiRect::all(px(1)),
                                border_radius: BorderRadius::all(px(8)),
                                ..default()
                            },
                            BorderColor::all(style::BUTTON_HOVER),
                        ));
                    }
                }
            });
            if no_deck {
                col.spawn(Node { height: px(z.dropdown), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() })
                    .with_children(|line| {
                        line.spawn((
                            style::button("Build a deck", Look::Chosen),
                            observe(|_: On<Activate>, mut screen: ResMut<NextState<Screen>>| screen.set(Screen::Decks)),
                        ));
                    });
                col.spawn(Node { min_height: px(34), ..default() })
                    .with_children(|m| {
                        m.spawn(style::centered("You have no deck yet.", style::SMALL, style::WARNING));
                    });
                return;
            }
            dropdown::spawn(
                col,
                side,
                &DropdownView {
                    library,
                    chosen,
                    open: open.0 == Some(side),
                    cursor: cursor.entry,
                    width: z.column,
                    height: z.dropdown,
                    scroll: scroll.0,
                },
                art,
            );
            col.spawn(Node { min_height: px(34), width: percent(100), justify_content: JustifyContent::Center, ..default() }).with_children(|m| {
                if let Some(why) = &form.lost[side as usize] {
                    m.spawn(style::centered(why.clone(), style::SMALL, style::WARNING));
                }
            });
        });
}

/// The Leader of deck `i` as a whole card, or an empty frame when the deck names none the set knows.
fn leader_picture(slot: &mut ChildSpawnerCommands, library: &Library, i: usize, width: f32, art: Option<&mut CardArt>) {
    let db = &library.db;
    match library.decks[i].list.leader.as_deref().and_then(|id| db.idx(id)) {
        Some(card) => card_grid::spawn_cell(
            slot,
            art,
            &Cell {
                def: db.def(card),
                card,
                width,
                role: Role::Hero,
                idle: false,
                banned: false,
                misfit: false,
                caption: false,
                cost: false,
                count: None,
                words: false,
                marked: false,
            },
        ),
        None => {
            slot.spawn((
                Node {
                    width: px(width),
                    height: px(card_h(width)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BorderColor::all(style::MUTED),
            ));
        }
    }
}

/// Start game, or the same words in grey with the reason under them.
fn start_game(page: &mut ChildSpawnerCommands, library: &Library, form: &StartForm, scale: f32) {
    let node = Node {
        width: px(260.0 * scale),
        height: px(54.0 * scale),
        margin: UiRect::top(px(10.0 * scale)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(px(6)),
        border: UiRect::all(px(1)),
        ..default()
    };
    if form.setup(library).is_some() {
        page.spawn((
            StartGameButton,
            Button,
            bevy::picking::hover::Hovered::default(),
            Look::Chosen,
            node,
            BorderColor::all(style::MUTED),
            BackgroundColor(style::CHOSEN),
            children![(style::text("Start game", style::HEADING, style::TEXT), Pickable::IGNORE)],
            observe(|_: On<Activate>, form: Res<StartForm>, library: Res<Library>, mut out: MessageWriter<UiCommand>| {
                if let Some((setup, at_random)) = form.setup(&library) {
                    out.write(UiCommand::StartWith(setup, at_random));
                }
            }),
        ));
    } else {
        page.spawn((node, BackgroundColor(style::BUTTON), children![style::text("Start game", style::HEADING, style::MUTED)]));
        page.spawn(style::centered(form.why_not(library), style::BODY, style::WARNING));
    }
}

/// The card read large, over the page: its picture beside its words. A click or Esc closes it.
fn spawn_reader(commands: &mut Commands, library: &Library, card: CardIdx, printed: Option<&Printed>, art: Option<&mut CardArt>) {
    let def = library.db.def(card);
    let mut detail = optcg_play::detail::card_detail(&library.db, card);
    crate::printed_text::with_printed(&mut detail, def, printed);
    let picture = art.and_then(|a| a.full(&def.id));
    let size = Vec2::new(300.0, 419.0);
    commands
        .spawn((
            LeaderReader(card),
            Button,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(16),
                ..default()
            },
            BackgroundColor(style::BARRIER),
            GlobalZIndex(40),
            observe(|_: On<Activate>, mut reading: ResMut<Reading>| reading.0 = None),
        ))
        .with_children(|r| {
            let frame = Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, border_radius: BorderRadius::all(px(12)), ..default() };
            match picture {
                Some(picture) => {
                    r.spawn((ImageNode::new(picture), frame, Pickable::IGNORE));
                }
                None => {
                    r.spawn((
                        Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..frame },
                        BackgroundColor(style::CARD_FACE),
                        Pickable::IGNORE,
                        children![style::centered(format!("{}\n{}", detail.name, detail.id), style::HEADING, style::MUTED)],
                    ));
                }
            }
            r.spawn((
                Node {
                    width: px(380),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    padding: UiRect::all(px(14)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(style::PANEL),
                Pickable::IGNORE,
            ))
            .with_children(|t| {
                let line = |t: &mut ChildSpawnerCommands, text: String, color: Color| {
                    t.spawn((style::text(text, style::SMALL, color), Pickable::IGNORE));
                };
                t.spawn((style::text(detail.name.clone(), style::HEADING, style::TEXT), Pickable::IGNORE));
                line(t, format!("{} \u{b7} {}", detail.kind, detail.id), style::MUTED);
                let mut numbers = vec![format!("Cost {}", detail.cost)];
                if detail.power > 0 {
                    numbers.push(format!("Power {}", detail.power));
                }
                line(t, numbers.join(" \u{b7} "), style::TEXT);
                line(t, detail.colors.join(" / "), style::MUTED);
                if !detail.types.is_empty() {
                    line(t, detail.types.join(" / "), style::MUTED);
                }
                if !detail.effect.is_empty() {
                    line(t, detail.effect.clone(), style::TEXT);
                }
                if !detail.trigger.is_empty() {
                    line(t, detail.trigger.clone(), style::TEXT);
                }
            });
        });
}
