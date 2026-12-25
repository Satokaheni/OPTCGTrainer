//! The splash page: the picture covers the window, the lights come on one by one, and a click or a
//! key goes on to the start page.

mod common;
mod pages_fixture;

use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use common::*;
use optcg_app::{Screen, SplashLight, SplashPicture};
use pages_fixture::*;

const SQUARE: UVec2 = UVec2::new(1000, 1000);

/// The pages at `size`, on the splash page, `frames` updates in (a tenth of a second each).
fn at_splash(size: UVec2, frames: usize) -> Fixture {
    let mut fx = fixture(size, 0);
    fx.app.world_mut().resource_mut::<NextState<Screen>>().set(Screen::Splash);
    updates(&mut fx.app, frames);
    assert_eq!(screen(&fx.app), Screen::Splash);
    fx
}

/// The lights lit so far, by their places.
fn lit(app: &mut App) -> Vec<usize> {
    let mut q = app.world_mut().query::<(&SplashLight, &Visibility)>();
    let mut found: Vec<usize> = q.iter(app.world()).filter(|(_, v)| **v != Visibility::Hidden).map(|(l, _)| l.0).collect();
    found.sort_unstable();
    found
}

#[test]
fn the_picture_covers_the_window_without_stretching() {
    for size in [SMALL, LARGE, SQUARE, UVec2::new(1800, 800)] {
        let mut fx = at_splash(size, 4);
        let app = &mut fx.app;
        let picture = rect_of::<SplashPicture>(app);
        let (w, h) = (size.x as f32, size.y as f32);
        assert!(picture.min.x <= 0.5 && picture.min.y <= 0.5 && picture.max.x >= w - 0.5 && picture.max.y >= h - 0.5, "{size}: no empty band: {picture:?}");
        assert!((picture.width() / picture.height() - 1.6).abs() < 0.01, "{size}: not stretched: {picture:?}");
        assert!((picture.center().x - w / 2.0).abs() <= 1.0 && (picture.center().y - h / 2.0).abs() <= 1.0, "{size}: cropped from the middle: {picture:?}");
    }
}

#[test]
fn the_lights_come_on_one_by_one_and_then_the_words() {
    let mut fx = at_splash(SMALL, 2);
    let app = &mut fx.app;
    assert!(texts(app).is_empty(), "no word while it loads: {:?}", texts(app));
    let early = lit(app).len();
    updates(app, 6);
    let later = lit(app).len();
    assert!(early < later && later < 33, "they come on over time: {early} then {later}");
    assert_eq!(lit(app), (0..later).collect::<Vec<_>>(), "in order");
    updates(app, 20);
    assert_eq!(lit(app).len(), 33, "all 33 are lit");
    assert_eq!(texts(app), ["Click to continue"], "the only words");
}

#[test]
fn a_click_and_a_key_each_lead_to_the_start_page() {
    for size in [SMALL, LARGE, SQUARE] {
        let mut fx = at_splash(size, 3);
        let app = &mut fx.app;
        let middle = Vec2::new(size.x as f32 / 2.0, size.y as f32 / 2.0);
        mouse(app, middle, bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
        click_at(app, middle);
        assert_eq!(screen(app), Screen::Splash, "{size}: a click while it loads goes nowhere");
        updates(app, 25);
        click_at(app, middle);
        updates(app, 3);
        assert_eq!(screen(app), Screen::Start, "{size}: a click goes on");
        let mut fx = at_splash(size, 25);
        key(&mut fx.app, KeyCode::Space);
        assert_eq!(screen(&fx.app), Screen::Start, "{size}: so does a key");
    }
}

#[test]
fn the_lights_lie_on_the_windows_of_the_picture() {
    let lights: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(optcg_cards::repo_path("engine/crates/app/assets/splash/lights.json")).expect("lights.json")).expect("json");
    let bytes = std::fs::read(optcg_cards::repo_path("engine/crates/app/assets/splash/splash.png")).expect("the picture");
    let image = Image::from_buffer(
        &bytes,
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::linear(),
        bevy::asset::RenderAssetUsages::default(),
    )
    .expect("the picture decodes");
    let (iw, ih) = (image.width() as f32, image.height() as f32);
    for size in [SMALL, LARGE, SQUARE] {
        let mut fx = at_splash(size, 40);
        let app = &mut fx.app;
        let picture = rect_of::<SplashPicture>(app);
        let mut q = app.world_mut().query::<(Entity, &SplashLight)>();
        let found: Vec<(Entity, usize)> = q.iter(app.world()).map(|(e, l)| (e, l.0)).collect();
        assert_eq!(found.len(), 33);
        for (e, i) in found {
            let want = &lights["lights"][i];
            let (x, y, w, h) = (want["x"].as_f64().expect("x") as f32, want["y"].as_f64().expect("y") as f32, want["w"].as_f64().expect("w") as f32, want["h"].as_f64().expect("h") as f32);
            let r = rect(app, e);
            let at = Vec2::new(picture.min.x + x * picture.width(), picture.min.y + y * picture.height());
            assert!((r.center() - at).length() <= 1.0, "{size}: light {i} is where the window is: {r:?} vs {at:?}");
            assert!((r.width() - w * picture.width()).abs() <= 1.0 && (r.height() - h * picture.height()).abs() <= 1.0, "{size}: light {i} has the window's size");
            // The picture's own pixel there is the dark pane of a window.
            let pixel = image.get_color_at((x * iw) as u32, (y * ih) as u32).expect("a pixel").to_srgba();
            let (red, green, blue) = (pixel.red * 255.0, pixel.green * 255.0, pixel.blue * 255.0);
            assert!((red - 58.0).abs() < 14.0 && (green - 42.0).abs() < 14.0 && (blue - 34.0).abs() < 14.0, "light {i} lies on a window's pane: ({red:.0}, {green:.0}, {blue:.0})");
        }
    }
}

#[test]
fn the_first_frame_is_drawn_before_the_art_is_ready_and_the_lights_follow_the_count() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};
    let gate = Arc::new(AtomicUsize::new(0));
    let slow = gate.clone();
    let ids: Vec<String> = (0..10).map(|i| format!("card-{i}")).collect();
    let seen = AtomicUsize::new(0);
    // A slow fake loader: each card waits for the test to let it through.
    let progress = optcg_app::art::ArtProgress::start(ids, 1, move |_| {
        let n = seen.fetch_add(1, Ordering::Relaxed);
        while slow.load(Ordering::Acquire) <= n {
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let wait_for = |count: usize| {
        let until = Instant::now() + Duration::from_secs(5);
        while progress.done() < count && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(progress.done(), count);
    };
    let mut fx = fixture(SMALL, 0);
    fx.app.insert_resource(progress.clone());
    fx.app.world_mut().resource_mut::<NextState<Screen>>().set(Screen::Splash);
    updates(&mut fx.app, 2);
    let app = &mut fx.app;
    assert_eq!(count::<SplashPicture>(app), 1, "the first frames are drawn with nothing loaded");
    assert_eq!(progress.done(), 0);
    updates(app, 30);
    assert_eq!(lit(app).len(), 0, "three seconds on, and with no card done no light is lit");
    assert!(texts(app).is_empty());

    gate.store(5, Ordering::Release);
    wait_for(5);
    updates(app, 3);
    assert_eq!(lit(app).len(), 17, "half of the cards, half of the 33 lights (rounded up)");
    assert!(texts(app).is_empty(), "no words before it is done");

    gate.store(10, Ordering::Release);
    wait_for(10);
    updates(app, 3);
    assert_eq!(lit(app).len(), 33);
    assert_eq!(texts(app), ["Click to continue"]);
}

#[test]
fn click_to_continue_waits_for_the_last_card() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};
    let gate = Arc::new(AtomicUsize::new(0));
    let slow = gate.clone();
    let ids: Vec<String> = (0..41).map(|i| format!("card-{i}")).collect();
    let seen = AtomicUsize::new(0);
    let progress = optcg_app::art::ArtProgress::start(ids, 1, move |_| {
        let n = seen.fetch_add(1, Ordering::Relaxed);
        while slow.load(Ordering::Acquire) <= n {
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let wait_for = |count: usize| {
        let until = Instant::now() + Duration::from_secs(5);
        while progress.done() < count && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(progress.done(), count);
    };
    let mut fx = fixture(SMALL, 0);
    fx.app.insert_resource(progress.clone());
    fx.app.world_mut().resource_mut::<NextState<Screen>>().set(Screen::Splash);
    gate.store(40, Ordering::Release);
    wait_for(40);
    updates(&mut fx.app, 30);
    let app = &mut fx.app;
    assert!(lit(app).len() < 33, "one card short: not every light is lit ({})", lit(app).len());
    assert!(texts(app).is_empty(), "and no words: {:?}", texts(app));
    let middle = Vec2::new(SMALL.x as f32 / 2.0, SMALL.y as f32 / 2.0);
    mouse(app, middle, bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    click_at(app, middle);
    assert_eq!(screen(app), Screen::Splash, "a click goes nowhere yet");
    gate.store(41, Ordering::Release);
    wait_for(41);
    updates(app, 3);
    assert_eq!((lit(app).len(), texts(app)), (33, vec!["Click to continue".to_owned()]));
}
