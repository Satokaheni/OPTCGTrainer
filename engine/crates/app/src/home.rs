//! The start page: three large buttons, and one line when a deck has unsaved work. Nothing else.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use optcg_play::decks::offered_unsaved;

use crate::deck_screen::{DeckCommand, DeckFolders};
use crate::style::{self, Look};
use crate::{Library, Screen, StartNotice};

pub(crate) struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DeckCommand>()
            .init_resource::<Unsaved>()
            .add_systems(OnEnter(Screen::Start), open)
            .add_systems(OnExit(Screen::Start), close)
            .add_systems(Update, redraw.run_if(in_state(Screen::Start)));
    }
}

/// Which button of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeChoice {
    DeckBuilder,
    Play,
    VsAi,
}

/// One of the three large buttons, in the order of the row.
#[derive(Component)]
pub struct HomeButton(pub HomeChoice);

#[derive(Component)]
struct PageRoot;

/// The decks with unsaved work that a run which ended left behind, as the page was opened: the
/// file's name of the first, which "Open it" opens, and how many there are.
#[derive(Resource, Default)]
struct Unsaved {
    first: Option<String>,
    count: usize,
}

/// The window's size against the smallest one the board works in, 1280 by 800 points: 1 there,
/// and more in a bigger window of the same shape, so that pages grow with it.
pub(crate) fn page_scale(cameras: &Query<&Camera>) -> f32 {
    let size = cameras.iter().find_map(Camera::logical_target_size).unwrap_or(Vec2::new(1280.0, 800.0));
    (size.y / 800.0).min(size.x / 1280.0).clamp(1.0, 1.5)
}

fn open(library: Res<Library>, folders: Option<Res<DeckFolders>>, mut unsaved: ResMut<Unsaved>) {
    let found = folders.map(|f| offered_unsaved(&f.root, &library.db)).unwrap_or_default();
    unsaved.first = found.first().map(|u| u.id.clone());
    unsaved.count = found.len();
}

fn close(mut commands: Commands, roots: Query<Entity, With<PageRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

fn redraw(
    mut commands: Commands,
    notice: Res<StartNotice>,
    unsaved: Res<Unsaved>,
    cameras: Query<&Camera>,
    roots: Query<Entity, With<PageRoot>>,
    mut drawn_at: Local<f32>,
) {
    let scale = page_scale(&cameras);
    if !(roots.is_empty() || notice.is_changed() || unsaved.is_changed() || *drawn_at != scale) {
        return;
    }
    *drawn_at = scale;
    for root in &roots {
        commands.entity(root).despawn();
    }
    let wide = 300.0 * scale;
    commands
        .spawn((
            PageRoot,
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(36.0 * scale),
                ..default()
            },
            BackgroundColor(style::BACKGROUND),
        ))
        .with_children(|root| {
            root.spawn(Node { column_gap: px(32.0 * scale), ..default() }).with_children(|row| {
                for choice in [HomeChoice::DeckBuilder, HomeChoice::Play, HomeChoice::VsAi] {
                    tile(row, choice, wide, scale);
                }
            });
            if let Some(notice) = &notice.0 {
                root.spawn(style::text(notice.clone(), style::BODY, style::WARNING));
            }
            if unsaved.count > 0 {
                root.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(|line| {
                    let words = match unsaved.count {
                        1 => "1 deck has unsaved work".to_owned(),
                        n => format!("{n} decks have unsaved work"),
                    };
                    line.spawn(style::text(words, style::BODY, style::WARNING));
                    let (label, id) = if unsaved.count == 1 { ("Open it", unsaved.first.clone()) } else { ("Show them", None) };
                    line.spawn((
                        style::button(label, Look::Plain),
                        observe(move |_: On<Activate>, mut screen: ResMut<NextState<Screen>>, mut out: MessageWriter<DeckCommand>| {
                            if let Some(id) = &id {
                                out.write(DeckCommand::OpenUnsaved(id.clone()));
                            }
                            screen.set(Screen::Decks);
                        }),
                    ));
                });
            }
        });
}

/// What each button says: its name, and one short line.
fn words(choice: HomeChoice) -> (&'static str, &'static str) {
    match choice {
        HomeChoice::DeckBuilder => ("Deck Builder", "Build a new deck or edit one."),
        HomeChoice::Play => ("Play", "Against other people."),
        HomeChoice::VsAi => ("Play vs AI", "Play a game against the AI."),
    }
}

/// Where a button leads. Play, against other people, leads nowhere yet.
fn destination(choice: HomeChoice) -> Option<Screen> {
    match choice {
        HomeChoice::DeckBuilder => Some(Screen::Decks),
        HomeChoice::Play => None,
        HomeChoice::VsAi => Some(Screen::VsAi),
    }
}

fn tile(row: &mut ChildSpawnerCommands, choice: HomeChoice, wide: f32, scale: f32) {
    let (name, line) = words(choice);
    let node = Node {
        width: px(wide),
        height: px(wide * 1.15),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexStart,
        row_gap: px(12.0 * scale),
        padding: UiRect::new(px(16), px(16), px(48.0 * scale), px(16)),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(10)),
        ..default()
    };
    let destination = destination(choice);
    let enabled = destination.is_some();
    let mut tile = row.spawn((HomeButton(choice), node, BorderColor::all(if enabled { style::MUTED } else { style::BUTTON })));
    match destination {
        Some(screen) => {
            tile.insert((
                Button,
                bevy::picking::hover::Hovered::default(),
                Look::Plain,
                BackgroundColor(style::BUTTON),
                observe(move |_: On<Activate>, mut next: ResMut<NextState<Screen>>| next.set(screen)),
            ));
        }
        None => {
            tile.insert(BackgroundColor(style::CENTER));
        }
    }
    let ink = if enabled { style::TEXT } else { style::MUTED };
    tile.with_children(|tile| {
        tile.spawn((Node { width: px(200.0 * scale), height: px(130.0 * scale), ..default() }, Pickable::IGNORE))
            .with_children(|art| drawing(art, choice, scale, enabled));
        tile.spawn((style::text(name, style::TITLE, ink), Pickable::IGNORE));
        tile.spawn((style::centered(line, style::BODY, style::MUTED), Pickable::IGNORE));
        if !enabled {
            tile.spawn((style::text("Coming later", style::BODY, style::WARNING), Pickable::IGNORE));
        }
    });
}

/// The simple drawing on a button, made of nodes, in a box 200 by 130 points at scale 1.
fn drawing(art: &mut ChildSpawnerCommands, choice: HomeChoice, scale: f32, enabled: bool) {
    let blue = if enabled { style::MINE_EDGE } else { style::MUTED };
    let red = if enabled { style::BOTS_EDGE } else { style::MUTED };
    match choice {
        HomeChoice::DeckBuilder => {
            // Three cards fanned out.
            for (turn, shift, edge) in [(-14.0, -34.0, style::MUTED), (14.0, 34.0, style::MUTED), (0.0, 0.0, blue)] {
                art.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(62.0 * scale),
                        height: px(87.0 * scale),
                        left: px((100.0 + shift - 31.0) * scale),
                        top: px(21.0 * scale),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    UiTransform::from_rotation(Rot2::degrees(turn)),
                    BorderColor::all(edge),
                    BackgroundColor(style::MAT_MINE),
                    Pickable::IGNORE,
                ));
            }
        }
        HomeChoice::Play => {
            person(art, 66.0 * scale, blue, scale);
            person(art, 134.0 * scale, red, scale);
        }
        HomeChoice::VsAi => {
            person(art, 62.0 * scale, blue, scale);
            // The AI: a rounded square with two eyes.
            art.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(116.0 * scale),
                    top: px(37.0 * scale),
                    width: px(56.0 * scale),
                    height: px(56.0 * scale),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(12)),
                    justify_content: JustifyContent::SpaceEvenly,
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(px(8)),
                    ..default()
                },
                BorderColor::all(red),
                BackgroundColor(style::MAT_BOTS),
                Pickable::IGNORE,
            ))
            .with_children(|face| {
                for _ in 0..2 {
                    face.spawn((
                        Node { width: px(9.0 * scale), height: px(9.0 * scale), border_radius: BorderRadius::all(px(99)), ..default() },
                        BackgroundColor(red),
                        Pickable::IGNORE,
                    ));
                }
            });
        }
    }
}

/// A head over shoulders, with its middle `middle` points from the left of the drawing.
fn person(art: &mut ChildSpawnerCommands, middle: f32, color: Color, scale: f32) {
    art.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(middle - 13.0 * scale),
            top: px(22.0 * scale),
            width: px(26.0 * scale),
            height: px(26.0 * scale),
            border_radius: BorderRadius::all(px(99)),
            ..default()
        },
        BackgroundColor(color),
        Pickable::IGNORE,
    ));
    art.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(middle - 24.0 * scale),
            top: px(54.0 * scale),
            width: px(48.0 * scale),
            height: px(40.0 * scale),
            border_radius: BorderRadius::top(px(24.0 * scale)),
            ..default()
        },
        BackgroundColor(color),
        Pickable::IGNORE,
    ));
}

/// Makes the copies of the AI's decks in the person's own list, once (`play::decks::seed_prebuilt`),
/// and says in one line what went wrong when it can't: the app starts all the same.
pub(crate) fn seed_copies(root: &std::path::Path) -> Option<String> {
    optcg_play::decks::seed_prebuilt(root).err().map(|why| format!("The copies of the AI's decks weren't made: {why}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn temp(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("optcg-app-seed-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("decks/mine")).expect("a folder");
        std::fs::write(dir.join("decks/rocks.txt"), "1xOP17-039\n").expect("a training deck");
        dir
    }

    #[test]
    fn the_copies_are_made_once_and_a_failure_is_one_line() {
        let dir = temp("once");
        assert_eq!(seed_copies(&dir), None);
        assert!(dir.join("decks/mine/Rocks copy.txt").is_file());
        std::fs::remove_dir_all(&dir).expect("gone");

        let dir = temp("readonly");
        std::fs::set_permissions(dir.join("decks/mine"), std::fs::Permissions::from_mode(0o555)).expect("read only");
        let line = seed_copies(&dir).expect("a line");
        std::fs::set_permissions(dir.join("decks/mine"), std::fs::Permissions::from_mode(0o755)).expect("writable");
        assert!(line.starts_with("The copies of the AI's decks weren't made: ") && !line.contains('\n'), "{line}");
        std::fs::remove_dir_all(&dir).expect("gone");
    }
}
