//! How long the page takes to redraw: one `app.update()` with the whole board rebuilt and laid out (no GPU), on the
//! fullest tables, at both sizes. Under 33 ms each. The numbers print; they count only on a quiet Mac, so the test
//! asserts the limit only when the load is under 8 (`FRAME_TIME_STRICT` forces it). Run it with `--ignored --nocapture`.

mod common;

use std::time::Instant;

use bevy::prelude::*;
use common::*;
use optcg_app::UiCommand;
use optcg_core::Seat;
use optcg_play::session::First;

const SMALL: UVec2 = UVec2::new(1280, 800);
const LARGE: UVec2 = UVec2::new(1600, 1000);

fn load() -> f32 {
    let out = std::process::Command::new("uptime").output().expect("uptime");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.rsplit("averages:").next().and_then(|t| t.split([' ', ',']).find(|w| !w.is_empty())).and_then(|w| w.parse().ok()).unwrap_or(99.0)
}

fn measure(app: &mut App, tools: bool, show_all: bool) -> (f64, f64) {
    play_mut(app).show_all = show_all;
    if tools != play(app).tools_open {
        send(app, UiCommand::ToggleTools);
    }
    updates(app, 4);
    let mut times: Vec<f64> = (0..40)
        .map(|_| {
            play_mut(app).dirty = true;
            let at = Instant::now();
            app.update();
            at.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
    (times[times.len() / 2], times[times.len() - 1])
}

#[test]
#[ignore = "measures time: run alone on a quiet Mac, with --nocapture"]
fn a_redraw_of_the_fullest_table_takes_under_33_ms() {
    let load_before = load();
    let mut worst = 0.0f64;
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("frame-time");
        let mut app = layout_app_sized(&dir.0, size);
        pickable(&mut app);
        let setup = setup(&app, First::Me, 1);
        send(&mut app, UiCommand::Start(setup));
        updates(&mut app, 3);
        put_in_position(&mut app, |s| {
            s.field(Seat::P0, &[FILLER; 5])
                .field(Seat::P1, &[FILLER; 5])
                .hand(Seat::P0, &[FILLER; 10])
                .hand(Seat::P1, &[FILLER; 12])
                .trash(Seat::P0, &[FILLER; 20])
                .trash(Seat::P1, &[FILLER; 20])
                .life(Seat::P0, &[FILLER; 5])
                .life(Seat::P1, &[FILLER; 5])
                .don(Seat::P0, 6, 4, 0)
                .don(Seat::P1, 5, 5, 0)
        });
        for (what, tools, all) in [("fullest table", false, false), ("fullest table, Tools open", true, false), ("fullest table, Show everything", false, true)] {
            let (median, max) = measure(&mut app, tools, all);
            println!("FRAME {size}: {what}: median {median:.1} ms, worst {max:.1} ms");
            worst = worst.max(median);
        }
        // A window over the table: a search of four cards with a hand of ten.
        mr3_search(&mut app, 9, NOTHING_TO_TAKE);
        let (median, max) = measure(&mut app, false, false);
        println!("FRAME {size}: a search window over a hand of ten: median {median:.1} ms, worst {max:.1} ms");
        worst = worst.max(median);
    }
    let load_after = load();
    println!("FRAME load before {load_before}, after {load_after}");
    if load_before.max(load_after) < 8.0 || std::env::var("FRAME_TIME_STRICT").is_ok() {
        assert!(worst < 33.0, "a redraw takes {worst:.1} ms");
    } else {
        println!("FRAME the Mac is busy: the numbers are unreliable and the limit is not asserted");
    }
}
