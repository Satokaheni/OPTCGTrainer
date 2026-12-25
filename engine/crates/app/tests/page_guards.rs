//! Guards the old tests gave and the page still owes (review I5): a replay draws nothing that acts and opens no window
//! at the AI's decisions with Show everything off, the AI's turn draws nothing that acts, and a long deck name stays in
//! the left part. Taken over from the reviewer's probes.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    BotSpeed, ConfirmButton, DonGive, DonMinus, DonPlus, DonTarget, DontPlayButton, DontUseTrigger, EndTurnButton, Library, NoneButton,
    OptionButton, PlayAnywayButton, PopUpWindow, PutBackButton, SendPicks, UiCommand, UseTrigger,
};
use optcg_core::rng::Rng;
use optcg_core::Seat;
use optcg_play::session::{Session, Waiting};

const ME: Seat = Seat::P0;

fn count<C: Component>(app: &mut App) -> usize {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    q.iter(app.world()).count()
}

/// Every thing on the page that plays or answers a move.
fn acting(app: &mut App) -> Vec<(&'static str, usize)> {
    vec![
        ("OptionButton", count::<OptionButton>(app)),
        ("EndTurnButton", count::<EndTurnButton>(app)),
        ("ConfirmButton", count::<ConfirmButton>(app)),
        ("NoneButton", count::<NoneButton>(app)),
        ("UseTrigger", count::<UseTrigger>(app)),
        ("DontUseTrigger", count::<DontUseTrigger>(app)),
        ("SendPicks", count::<SendPicks>(app)),
        ("PutBackButton", count::<PutBackButton>(app)),
        ("DonTarget", count::<DonTarget>(app)),
        ("DonGive", count::<DonGive>(app)),
        ("DonPlus", count::<DonPlus>(app)),
        ("DonMinus", count::<DonMinus>(app)),
        ("PlayAnywayButton", count::<PlayAnywayButton>(app)),
        ("DontPlayButton", count::<DontPlayButton>(app)),
    ]
}

fn fresh_page(dir: &std::path::Path) -> App {
    let mut app = layout_app(dir);
    pickable(&mut app);
    let live = app.world().resource::<Library>().sets.named("1.46b").expect("the live set loads");
    app.world_mut().resource_mut::<Library>().db = live;
    let setup = setup(&app, optcg_play::session::First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 3);
    app
}

/// The old `a_replay_draws_nothing_that_acts` (replay.rs, removed), on the new page: every move of a replay, with
/// Show everything off and on, and with my Leader selected.
#[test]
fn a_replay_draws_nothing_that_acts() {
    let dir = TempDir::new("replay-acts");
    let mut app = replay_in(layout_app(&dir.0), |_| {});
    let end = play(&app).replay.as_ref().expect("a replay").replay.fits();
    let mut found: Vec<String> = Vec::new();
    let mut moves = 0;
    let (mut ai_windows, mut ai_windows_all) = (0usize, 0usize);
    for show_all in [false, true] {
        if play(&app).show_all != show_all {
            send(&mut app, UiCommand::ToggleShowAll);
        }
        for k in 0..=end {
            send(&mut app, UiCommand::ReplayTo(k));
            updates(&mut app, 2);
            if !play(&app).session.board(false).my_decision && count::<PopUpWindow>(&mut app) > 0 {
                if show_all { ai_windows_all += 1 } else { ai_windows += 1 }
            }
            for select in [false, true] {
                if select {
                    let leader = play(&app).session.board(false).me.leader.uid.expect("a uid");
                    send(&mut app, UiCommand::Select(leader));
                    updates(&mut app, 2);
                }
                for (name, n) in acting(&mut app) {
                    if n > 0 && found.len() < 40 {
                        found.push(format!("move {k} show_all {show_all} selected {select}: {name} x{n}"));
                    }
                }
            }
            moves += 1;
        }
    }
    println!("RV replay: {moves} moves looked at, {} with something that acts; windows at the AI's decisions: {ai_windows} (Show everything off), {ai_windows_all} (on)", found.len());
    for f in &found {
        println!("RV acts: {f}");
    }
    assert!(found.is_empty(), "a replay draws something that acts");
    assert_eq!(ai_windows, 0, "a replay with Show everything off opens a window at the AI's decisions");
    assert!(moves > 40, "{moves} moves looked at");
}

#[test]
fn the_ais_turn_draws_nothing_that_acts() {
    let dir = TempDir::new("ai-turn");
    let mut app = fresh_page(&dir.0);
    play_mut(&mut app).speed = BotSpeed::Step;
    let mut found = Vec::new();
    let mut decisions = 0;
    let mut rng = Rng::new(5);
    for _ in 0..3_000 {
        match play(&app).session.waiting() {
            Waiting::Over(_) => break,
            Waiting::Bot => {
                decisions += 1;
                let leader = play(&app).session.board(false).me.leader.uid.expect("a uid");
                for select in [false, true] {
                    if select {
                        send(&mut app, UiCommand::Select(leader));
                        updates(&mut app, 2);
                    }
                    for (name, n) in acting(&mut app) {
                        if n > 0 && name != "EndTurnButton" && found.len() < 20 {
                            let words: Vec<String> = {
                                let buttons: Vec<Entity> = {
                                    let mut q = app.world_mut().query_filtered::<Entity, Or<(With<OptionButton>, With<DonGive>)>>();
                                    q.iter(app.world()).collect()
                                };
                                let mut q = app.world_mut().query::<(Entity, &Text)>();
                                let texts: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
                                texts.into_iter().filter(|(e, _)| buttons.iter().any(|b| *e == *b || under(&app, *e, *b))).map(|(_, t)| t).collect()
                            };
                            let b = play(&app).session.board(false);
                            found.push(format!("move {} selected {select}: {name} x{n} words {words:?} my_decision {} turn of {:?} phase {:?} my options {}", serial(&app), b.my_decision, play(&app).session.game().turn_player(), b.phase, play(&app).session.options().len()));
                        }
                    }
                }
                send(&mut app, UiCommand::NextBotMove);
                updates(&mut app, 2);
            }
            Waiting::Me => update_choosing(&mut app, &mut rng),
        }
    }
    println!("RV AI turn: {decisions} AI decisions, {} with something that acts", found.len());
    for f in &found {
        println!("RV acts: {f}");
    }
    assert!(decisions > 20);
    assert!(found.is_empty());
}

/// The old `the_player_labels_fit_the_margin_with_both_panels_open` (layout.rs, removed): a long deck name stays
/// inside the left part, at both sizes and with Tools open, and is cut.
#[test]
fn a_long_deck_name_fits_the_left_part() {
    use optcg_app::{LeftPart, PlayerLabel};
    let long = "A deck whose name goes on and on and on past the margin";
    let mut bad = Vec::new();
    for size in [UVec2::new(1280, 800), UVec2::new(1600, 1000)] {
        let dir = TempDir::new("label");
        let mut app = layout_app_sized(&dir.0, size);
        let setup = setup(&app, optcg_play::session::First::Me, 1);
        send(&mut app, UiCommand::Start(setup));
        updates(&mut app, 3);
        for tools in [false, true] {
            {
                let mut p = play_mut(&mut app);
                p.setup.mine.name = long.to_owned();
                p.setup.bots.name = long.to_owned();
                let placeholder = Session::around(p.session.game().clone(), ME);
                p.session = std::mem::replace(&mut p.session, placeholder).named([long, long]);
                p.tools_open = tools;
                p.dirty = true;
            }
            updates(&mut app, 8);
            let left = {
                let mut q = app.world_mut().query_filtered::<Entity, With<LeftPart>>();
                let e = q.iter(app.world()).next().expect("the left part");
                rect(&app, e)
            };
            let labels: Vec<Entity> = {
                let mut q = app.world_mut().query_filtered::<Entity, With<PlayerLabel>>();
                q.iter(app.world()).collect()
            };
            for label in labels {
                let mut stack = vec![label];
                while let Some(e) = stack.pop() {
                    if let Some(t) = app.world().get::<Text>(e) {
                        let r = rect(&app, e);
                        if r.max.x > left.max.x + 0.5 || r.min.x < left.min.x - 0.5 || r.height() > 40.0 {
                            bad.push(format!("{size} tools {tools}: {:?} at {r:?} in {left:?}", t.0));
                        } else {
                            println!("RV label {size} tools {tools}: {:?} at {r:?}", t.0);
                        }
                    }
                    if let Some(children) = app.world().get::<Children>(e) {
                        stack.extend(children.iter());
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
