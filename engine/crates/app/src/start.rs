//! The start screen: pick both decks, my seat, who goes first and the seed, then start, or
//! continue the newest unfinished game.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use optcg_core::Seat;
use optcg_play::playtest::latest_unfinished;
use optcg_play::session::{First, GameSetup};

use crate::style::{self, Look};
use crate::{Library, Screen, Seeds, StartNotice, UiCommand};

pub struct StartPlugin;

impl Plugin for StartPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Start), open)
            .add_systems(OnExit(Screen::Start), close)
            .add_systems(
                Update,
                (redraw.run_if(in_state(Screen::Start)), style::paint_buttons),
            );
    }
}

/// The picks on the start screen. A deck is an index into `Library.decks`, and only a deck the
/// engine can play is ever picked.
#[derive(Resource)]
struct StartForm {
    mine: Option<usize>,
    bots: Option<usize>,
    me: Seat,
    first: First,
    seed: u64,
    unfinished: Option<PathBuf>,
}

#[derive(Component)]
struct StartRoot;

#[derive(Clone, Copy)]
enum Side {
    Mine,
    Bots,
}

impl StartForm {
    fn new(library: &Library) -> StartForm {
        let playable = |name: &str| {
            let n = library.decks.len();
            let ok = |i: &usize| library.decks[*i].refusal.is_none();
            (0..n)
                .filter(ok)
                .find(|&i| library.decks[i].file.name == name)
                .or_else(|| (0..n).find(ok))
        };
        StartForm {
            mine: playable("rocks"),
            bots: playable("buggy_user"),
            me: Seat::P0,
            first: First::CoinFlip,
            seed: 0,
            unfinished: None,
        }
    }

    fn setup(&self, library: &Library) -> Option<GameSetup> {
        Some(GameSetup {
            mine: library.decks[self.mine?].file.clone(),
            bots: library.decks[self.bots?].file.clone(),
            me: self.me,
            first: self.first,
            seed: self.seed,
        })
    }

    fn deck(&mut self, side: Side) -> &mut Option<usize> {
        match side {
            Side::Mine => &mut self.mine,
            Side::Bots => &mut self.bots,
        }
    }
}

/// Picks keep from one visit to the next. The seed and the unfinished game are new each time.
fn open(
    mut commands: Commands,
    library: Res<Library>,
    mut seeds: ResMut<Seeds>,
    form: Option<ResMut<StartForm>>,
) {
    let seed = seeds.next_seed();
    let unfinished = latest_unfinished(&library.playtests_dir);
    match form {
        Some(mut form) => {
            form.seed = seed;
            form.unfinished = unfinished;
        }
        None => commands.insert_resource(StartForm {
            seed,
            unfinished,
            ..StartForm::new(&library)
        }),
    }
}

fn close(mut commands: Commands, roots: Query<Entity, With<StartRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

fn redraw(
    mut commands: Commands,
    form: Option<Res<StartForm>>,
    notice: Res<StartNotice>,
    library: Res<Library>,
    roots: Query<Entity, With<StartRoot>>,
) {
    let Some(form) = form else { return };
    if !(form.is_changed() || notice.is_changed() || roots.is_empty()) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    commands
        .spawn((
            StartRoot,
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                min_height: px(0),
                padding: UiRect::all(px(32)),
                row_gap: px(18),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(style::BACKGROUND),
            bevy::ui_widgets::ScrollArea,
        ))
        .with_children(|root| {
            root.spawn(style::text(
                "Rust engine – test board",
                style::TITLE,
                style::TEXT,
            ));
            root.spawn(Node {
                column_gap: px(48),
                ..default()
            })
            .with_children(|lists| {
                for (side, title) in [(Side::Mine, "Your deck"), (Side::Bots, "The bot's deck")] {
                    lists.spawn(column()).with_children(|list| {
                        list.spawn(style::text(title, style::HEADING, style::TEXT));
                        deck_list(list, &library, &form, side);
                    });
                }
            });
            choice_row(
                root,
                "Your seat",
                &[("Player 1", Seat::P0), ("Player 2", Seat::P1)],
                form.me,
                |form, seat| {
                    form.me = seat;
                },
            );
            choice_row(
                root,
                "Who goes first",
                &[
                    ("You", First::Me),
                    ("The bot", First::Bot),
                    ("Coin flip", First::CoinFlip),
                ],
                form.first,
                |form, first| form.first = first,
            );
            root.spawn(row()).with_children(|row| {
                row.spawn(style::text(
                    format!("Seed: {}", form.seed),
                    style::BODY,
                    style::TEXT,
                ));
                row.spawn((
                    style::button("New seed", Look::Plain),
                    observe(
                        |_: On<Activate>, mut form: ResMut<StartForm>, mut seeds: ResMut<Seeds>| {
                            form.seed = seeds.next_seed();
                        },
                    ),
                ));
            });
            root.spawn(row()).with_children(|row| {
                if form.setup(&library).is_some() {
                    row.spawn((
                        style::button("Start", Look::Chosen),
                        observe(
                            |_: On<Activate>,
                             form: Res<StartForm>,
                             library: Res<Library>,
                             mut out: MessageWriter<UiCommand>| {
                                if let Some(setup) = form.setup(&library) {
                                    out.write(UiCommand::Start(setup));
                                }
                            },
                        ),
                    ));
                } else {
                    row.spawn(style::text(
                        "There is no playable deck in decks/.",
                        style::BODY,
                        style::WARNING,
                    ));
                }
                if let Some(path) = form.unfinished.clone() {
                    let name = path
                        .file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    row.spawn((
                        style::button(format!("Continue unfinished game ({name})"), Look::Plain),
                        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                            out.write(UiCommand::Continue(path.clone()));
                        }),
                    ));
                }
            });
            if let Some(notice) = &notice.0 {
                root.spawn(style::text(notice.clone(), style::BODY, style::WARNING));
            }
        });
}

fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        min_width: px(320),
        ..default()
    }
}

fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(12),
        ..default()
    }
}

/// One deck list. A deck the engine can't play is greyed, with its reason, and has no button.
fn deck_list(list: &mut ChildSpawnerCommands, library: &Library, form: &StartForm, side: Side) {
    let picked = match side {
        Side::Mine => form.mine,
        Side::Bots => form.bots,
    };
    for (i, deck) in library.decks.iter().enumerate() {
        let name = deck.file.name.clone();
        match &deck.refusal {
            Some(why) => {
                list.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(px(14), px(4)),
                    ..default()
                })
                .with_children(|refused| {
                    refused.spawn(style::text(name, style::BODY, style::MUTED));
                    refused.spawn(style::text(why.clone(), style::SMALL, style::MUTED));
                });
            }
            None => {
                let look = if picked == Some(i) {
                    Look::Chosen
                } else {
                    Look::Plain
                };
                list.spawn((
                    style::button(name, look),
                    observe(move |_: On<Activate>, mut form: ResMut<StartForm>| {
                        *form.deck(side) = Some(i);
                    }),
                ));
            }
        }
    }
}

/// A labelled row of buttons, one per value, the current one shown as picked.
fn choice_row<T: Copy + PartialEq + Send + Sync + 'static>(
    root: &mut ChildSpawnerCommands,
    label: &str,
    choices: &[(&str, T)],
    current: T,
    pick: fn(&mut StartForm, T),
) {
    root.spawn(row()).with_children(|row| {
        row.spawn(style::text(format!("{label}:"), style::BODY, style::TEXT));
        for &(name, value) in choices {
            let look = if value == current {
                Look::Chosen
            } else {
                Look::Plain
            };
            row.spawn((
                style::button(name, look),
                observe(move |_: On<Activate>, mut form: ResMut<StartForm>| pick(&mut form, value)),
            ));
        }
    });
}
