//! The splash page, the first page of the app: the island of scholars at dusk, drawn to cover the
//! window. The tree's windows light up one by one as the app loads, loose pages drift, and once
//! it is ready the only words are "Click to continue". A click or any key goes on to the start page.
//!
//! The picture and the places of its lights and pages are in `assets/splash/`, embedded in the
//! program so that it finds them from any folder. The places are fractions of the 16:10 picture.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::picking::events::PointerClick;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

use crate::style;
use crate::Screen;

const PICTURE: &[u8] = include_bytes!("../assets/splash/splash.png");
const PLACES: &str = include_str!("../assets/splash/lights.json");

/// How long the lights take to come on when loading is instant.
const LIGHT_SECS: f32 = 1.5;
/// The picture's shape.
const FRAME: (f32, f32) = (16.0, 10.0);

pub(crate) struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Splash), open)
            .add_systems(OnExit(Screen::Splash), close)
            .add_systems(
                Update,
                (redraw, light_up, drift, go_on).chain().run_if(in_state(Screen::Splash)),
            );
    }
}

/// The picture, drawn to cover the window.
#[derive(Component)]
pub struct SplashPicture;

/// One window light, by its place in `lights.json`.
#[derive(Component)]
pub struct SplashLight(pub usize);

#[derive(Component)]
struct SplashRoot;

#[derive(Component)]
struct SplashPage(usize);

#[derive(Component)]
struct SplashWords;

/// Where something lies in the picture: its middle and its size, as fractions of it.
#[derive(Clone, Copy)]
struct Place {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// What the page shows: the places, and the picture.
#[derive(Resource)]
struct Splash {
    lights: Vec<Place>,
    pages: Vec<Place>,
    light: Color,
    page: Color,
    words: String,
    picture: Option<Handle<Image>>,
    /// When the page opened, in seconds of the app's clock.
    since: f32,
    /// The window the page was drawn for, and where the picture lies in it.
    drawn: Option<(Vec2, Rect)>,
}

fn color_of(hex: &str) -> Color {
    Srgba::hex(hex).map_or(Color::WHITE, Color::from)
}

fn places(list: &serde_json::Value, tall: bool) -> Vec<Place> {
    let number = |v: &serde_json::Value, key: &str| v[key].as_f64().unwrap_or(0.0) as f32;
    list.as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            let w = number(p, "w");
            // A page of the drift has a width only: a sheet a little wider than tall.
            Place { x: number(p, "x"), y: number(p, "y"), w, h: if tall { number(p, "h") } else { w * 0.72 } }
        })
        .collect()
}

fn open(mut commands: Commands, time: Res<Time>, images: Option<ResMut<Assets<Image>>>) {
    let json: serde_json::Value = serde_json::from_str(PLACES).unwrap_or_default();
    let picture = images.and_then(|mut images| {
        Image::from_buffer(PICTURE, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::default())
            .inspect_err(|e| warn!("splash picture: {e}"))
            .ok()
            .map(|image| images.add(image))
    });
    commands.insert_resource(Splash {
        lights: places(&json["lights"], true),
        pages: places(&json["pages"], false),
        light: color_of(json["light_color"].as_str().unwrap_or("#FFCB6B")),
        page: color_of(json["page_color"].as_str().unwrap_or("#F5E9CC")),
        words: json["words"].as_str().unwrap_or("Click to continue").to_owned(),
        picture,
        since: time.elapsed_secs(),
        drawn: None,
    });
}

fn close(mut commands: Commands, roots: Query<Entity, With<SplashRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
    commands.remove_resource::<Splash>();
}

/// The window's size in points.
fn window_of(cameras: &Query<&Camera>) -> Vec2 {
    cameras.iter().find_map(Camera::logical_target_size).unwrap_or(Vec2::new(1280.0, 800.0))
}

/// Draws the page for the window's size: the picture covers it, cropped from the middle, and the
/// lights and pages lie over it. A resize draws it again.
fn redraw(
    mut commands: Commands,
    mut splash: Option<ResMut<Splash>>,
    cameras: Query<&Camera>,
    roots: Query<Entity, With<SplashRoot>>,
) {
    let Some(splash) = splash.as_deref_mut() else { return };
    let window = window_of(&cameras);
    if splash.drawn.is_some_and(|(was, _)| was == window) && !roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    // The picture's scale covers both sides of the window.
    let unit = (window.x / FRAME.0).max(window.y / FRAME.1);
    let size = Vec2::new(FRAME.0 * unit, FRAME.1 * unit);
    let at = (window - size) / 2.0;
    splash.drawn = Some((window, Rect::from_corners(at, at + size)));
    let lie = |p: &Place| (at.x + (p.x - p.w / 2.0) * size.x, at.y + (p.y - p.h / 2.0) * size.y, p.w * size.x, p.h * size.y);
    commands
        .spawn((
            SplashRoot,
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), overflow: Overflow::clip(), ..default() },
            BackgroundColor(style::BACKGROUND),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            let mut picture = root.spawn((
                SplashPicture,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x),
                    top: px(at.y),
                    width: px(size.x),
                    height: px(size.y),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            if let Some(handle) = &splash.picture {
                picture.insert(ImageNode::new(handle.clone()));
            }
            for (i, place) in splash.lights.iter().enumerate() {
                let (left, top, width, height) = lie(place);
                root.spawn((
                    SplashLight(i),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(left),
                        top: px(top),
                        width: px(width),
                        height: px(height),
                        // A window is round on top.
                        border_radius: BorderRadius::top(px(width / 2.0)),
                        ..default()
                    },
                    BackgroundColor(splash.light),
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ));
            }
            for (i, place) in splash.pages.iter().enumerate() {
                let (left, top, width, height) = lie(place);
                root.spawn((
                    SplashPage(i),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(left),
                        top: px(top),
                        width: px(width),
                        height: px(height),
                        border_radius: BorderRadius::all(px(1.5)),
                        ..default()
                    },
                    BackgroundColor(splash.page.with_alpha(0.92)),
                    Pickable::IGNORE,
                ));
            }
        });
}

/// How many lights are lit now, and whether the page is ready for a click. They come on over at
/// least `LIGHT_SECS`, and no faster than the card art is loaded: with half of it done, half of
/// them are lit. With no load to wait for, time alone lights them.
fn progress(splash: &Splash, now: f32, art: Option<&crate::art::ArtProgress>) -> (usize, bool) {
    let all = splash.lights.len();
    let by_time = (((now - splash.since) / LIGHT_SECS * all as f32) as usize).min(all);
    // The last light, and the click, wait for the last card.
    let by_count = art.map_or(all, |art| if art.finished() { all } else { ((art.fraction() * all as f32).ceil() as usize).min(all.saturating_sub(1)) });
    let lit = by_time.min(by_count);
    (lit, lit == all)
}

fn light_up(
    mut commands: Commands,
    splash: Option<Res<Splash>>,
    time: Res<Time>,
    art: Option<Res<crate::art::ArtProgress>>,
    mut lights: Query<(&SplashLight, &mut Visibility)>,
    roots: Query<Entity, With<SplashRoot>>,
    words: Query<(), With<SplashWords>>,
) {
    let Some(splash) = splash else { return };
    let (lit, ready) = progress(&splash, time.elapsed_secs(), art.as_deref());
    for (light, mut visibility) in &mut lights {
        let want = if light.0 < lit { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(want);
    }
    if ready
        && words.is_empty()
        && let Ok(root) = roots.single()
    {
        commands.entity(root).with_children(|root| {
            root.spawn((
                SplashWords,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: percent(5),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![style::text(splash.words.clone(), style::BODY, style::TEXT.with_alpha(0.75))],
            ));
        });
    }
}

/// The loose pages drift: slowly to and fro, a little turned.
fn drift(splash: Option<Res<Splash>>, time: Res<Time>, mut pages: Query<(&SplashPage, &mut UiTransform)>) {
    let Some(splash) = splash else { return };
    let Some((_, picture)) = splash.drawn else { return };
    let t = time.elapsed_secs();
    for (page, mut at) in &mut pages {
        let i = page.0 as f32;
        let (dx, dy) = ((t * 0.21 + i * 1.7).sin() * 0.012, (t * 0.17 + i * 2.3).cos() * 0.016);
        at.translation = Val2::px(dx * picture.width(), dy * picture.height());
        at.rotation = Rot2::radians((t * 0.25 + i).sin() * 0.35);
    }
}

/// A click or a key goes on, once the page is ready.
fn go_on(
    splash: Option<Res<Splash>>,
    time: Res<Time>,
    art: Option<Res<crate::art::ArtProgress>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut clicks: MessageReader<PointerClick>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let clicked = clicks.read().any(|c| c.button == PointerButton::Primary);
    let Some(splash) = splash else { return };
    let (_, ready) = progress(&splash, time.elapsed_secs(), art.as_deref());
    let pressed = keys.is_some_and(|keys| keys.get_just_pressed().next().is_some());
    if ready && (clicked || pressed) {
        screen.set(Screen::Start);
    }
}
