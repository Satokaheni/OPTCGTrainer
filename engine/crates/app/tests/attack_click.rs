//! Attacking by clicks: a card that can attack is clicked, the cards it can attack turn green, and
//! a click on one attacks. Windows over the table leave the panel free, and a replay's bar lies
//! flat over the mats.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::style;
use optcg_app::{Banner, CardNode, PopUpWindow, ReplayBar, UiCommand};
use optcg_core::{Action, Seat, Uid};
use optcg_play::session::First;

const SMALL: UVec2 = UVec2::new(1280, 800);
const LARGE: UVec2 = UVec2::new(1600, 1000);
const FILLER: &str = "OP17-045";
const BLOCKER: &str = "OP17-046";

/// A game at my Main Phase with a Character of mine that can attack and Characters of the AI's.
fn at_main(dir: &std::path::Path, size: UVec2) -> App {
    let mut app = layout_app_sized(dir, size);
    pickable(&mut app);
    let start = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(start));
    updates(&mut app, 3);
    put_in_position(&mut app, |s| {
        s.turn(5, Seat::P0)
            .field(Seat::P0, &[BLOCKER, FILLER])
            .field(Seat::P1, &[FILLER, BLOCKER])
            .rested_field(Seat::P1, &[FILLER])
            .hand(Seat::P0, &[FILLER])
            .don(Seat::P0, 5, 0, 5)
    });
    updates(&mut app, 3);
    app
}

fn node_of(app: &mut App, uid: Uid) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    q.iter(app.world())
        .find(|(_, n)| n.uid == Some(uid))
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("a box for {uid}"))
}

/// A point of `target` the mouse reaches.
fn reachable(app: &mut App, target: Entity) -> Vec2 {
    let r = rect(app, target);
    let (c, half) = (r.center(), r.half_size());
    (-9..=9)
        .flat_map(|y| (-9..=9).map(move |x| Vec2::new(x as f32, y as f32) / 9.5))
        .map(|f| c + half * f)
        .find(|&at| reaches(app, at, target))
        .unwrap_or_else(|| panic!("the mouse reaches {target:?} at {r:?}"))
}

fn click_card(app: &mut App, uid: Uid) {
    let node = node_of(app, uid);
    let at = reachable(app, node);
    click_at(app, at);
    updates(app, 3);
}

/// The cards with a green outline.
fn green(app: &mut App) -> Vec<Uid> {
    let mut q = app.world_mut().query::<(&CardNode, &Outline)>();
    let mut found: Vec<Uid> = q
        .iter(app.world())
        .filter(|(_, o)| o.color == style::ACTIONABLE && o.width != Val::Px(0.0))
        .filter_map(|(n, _)| n.uid)
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

fn attacker_of(app: &App) -> Uid {
    play(app).session.board(false).me.characters[0].uid.expect("a uid")
}

fn file_text(dir: &std::path::Path) -> String {
    let file = files(dir).pop().expect("the game's file");
    std::fs::read_to_string(file).expect("the file reads")
}

fn key(app: &mut App, code: KeyCode) {
    app.world_mut().write_message(bevy::input::keyboard::KeyboardInput {
        key_code: code,
        logical_key: bevy::input::keyboard::Key::Escape,
        state: bevy::input::ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    updates(app, 3);
}

/// A selected card that can attack lights only the cards it can attack, which are the engine's
/// targets, and nothing else is green while it is selected.
#[test]
fn a_selected_attacker_lights_only_its_targets() {
    let dir = TempDir::new("attack-lit");
    for size in [SMALL, LARGE] {
        let mut app = at_main(&dir.0, size);
        let before = green(&mut app);
        assert!(before.len() >= 3, "{size}: my cards with moves are green before: {before:?}");
        let attacker = attacker_of(&app);
        click_card(&mut app, attacker);
        assert_eq!(play(&app).selected, Some(attacker));
        let mut targets = play(&app).session.attack_targets(attacker);
        targets.sort_unstable();
        assert!(!targets.is_empty());
        assert_eq!(green(&mut app), targets, "{size}: the green cards are the engine's targets, and only they");
    }
}

/// A click on a green target attacks at once: the attacker and its target are two moves, saved
/// together.
#[test]
fn a_click_on_a_target_attacks() {
    let dir = TempDir::new("attack-go");
    for size in [SMALL, LARGE] {
        let mut app = at_main(&dir.0, size);
        let attacker = attacker_of(&app);
        click_card(&mut app, attacker);
        let target = *play(&app).session.attack_targets(attacker).last().expect("a target");
        let before = serial(&app);
        click_card(&mut app, target);
        assert_eq!(serial(&app), before + 2, "{size}: the attack and its target");
        assert!(play(&app).selected.is_none(), "{size}: the selection is dropped");
        let battle = play(&app).session.board(false).battle.expect("a battle begins");
        assert_eq!((battle.attacker, battle.defender), (attacker, Some(target)));
        let file = dir.0.join(play(&app).session.file_name());
        let saved = optcg_play::playtest::Playtest::load(&file).expect("the game's file");
        assert_eq!(saved.saved.choices.len() as u64, serial(&app), "{size}: both are saved");
    }
}

/// Esc, a click on the card again and a click elsewhere drop the selection: nothing has happened,
/// and the saved file is the same.
#[test]
fn esc_or_a_click_elsewhere_changes_nothing() {
    let dir = TempDir::new("attack-esc");
    let mut app = at_main(&dir.0, SMALL);
    app.add_systems(Update, optcg_app::keys);
    let attacker = attacker_of(&app);
    let (before, saved) = (serial(&app), file_text(&dir.0));
    click_card(&mut app, attacker);
    assert_eq!(play(&app).selected, Some(attacker));
    key(&mut app, KeyCode::Escape);
    assert!(play(&app).selected.is_none(), "Esc drops it");
    click_card(&mut app, attacker);
    click_card(&mut app, attacker);
    assert!(play(&app).selected.is_none(), "a click on the card again drops it");
    click_card(&mut app, attacker);
    let banner = one::<Banner>(&mut app);
    let at = rect(&app, banner).center() + Vec2::new(0.0, 0.0);
    // A click elsewhere: the middle of the question, which is no card.
    click_at(&mut app, at);
    updates(&mut app, 3);
    assert!(play(&app).selected.is_none(), "a click elsewhere drops it");
    assert_eq!(serial(&app), before);
    assert_eq!(file_text(&dir.0), saved, "the file is the same");
}

/// A click that lands after the game moved on does nothing: the target was lit for an earlier
/// decision.
#[test]
fn a_late_click_on_a_target_does_nothing() {
    let dir = TempDir::new("attack-late");
    let mut app = at_main(&dir.0, SMALL);
    let attacker = attacker_of(&app);
    click_card(&mut app, attacker);
    let target = play(&app).session.attack_targets(attacker)[0];
    let node = node_of(&mut app, target);
    let at = reachable(&mut app, node);
    mouse(&mut app, at, bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    // The game moves on behind the screen, which has not redrawn yet: I end my turn.
    let end = play(&app).session.options().iter().position(|o| o.action == Action::EndTurn).expect("End turn");
    let serial_now = serial(&app);
    play_mut(&mut app).session.choose(serial_now, end).expect("ends the turn");
    let moved = serial(&app);
    click_at(&mut app, at);
    updates(&mut app, 3);
    assert_eq!(serial(&app), moved, "the late click played nothing");
    assert!(play(&app).session.board(false).battle.is_none());
}

/// A game left between the attack and its target: the targets are green, the question says that the
/// attack has been declared, one click sends the pick, and Esc doesn't take it back.
#[test]
fn an_old_game_between_attack_and_target() {
    let dir = TempDir::new("attack-old");
    let mut app = at_main(&dir.0, SMALL);
    app.add_systems(Update, optcg_app::keys);
    let attacker = attacker_of(&app);
    let (index, serial_now) = (
        play(&app).session.options().iter().position(|o| o.action == Action::Attack(attacker)).expect("an attack"),
        serial(&app),
    );
    play_mut(&mut app).session.choose(serial_now, index).expect("declares the attack");
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    let declared = serial(&app);
    let question = one::<Banner>(&mut app);
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let words: Vec<String> = q.iter(app.world()).filter(|(e, _)| under(&app, *e, question)).map(|(_, t)| t.0.clone()).collect();
    assert!(words.iter().any(|w| w.contains("declared an attack")), "the question says so: {words:?}");
    let picks: Vec<Uid> = play(&app)
        .session
        .options()
        .iter()
        .filter_map(|o| match o.action {
            Action::Pick(u) => Some(u),
            _ => None,
        })
        .collect();
    let mut lit = green(&mut app);
    let mut want = picks.clone();
    lit.sort_unstable();
    want.sort_unstable();
    assert_eq!(lit, want, "the targets are green");
    key(&mut app, KeyCode::Escape);
    assert_eq!(serial(&app), declared, "Esc doesn't take the attack back");
    assert_eq!(green(&mut app), want, "the targets are still green");
    click_card(&mut app, picks[0]);
    assert_eq!(serial(&app), declared + 1, "one click sends the pick");
    assert!(play(&app).session.board(false).battle.is_some_and(|b| b.defender == Some(picks[0])));
}

/// A window covers the mats and my hand at most: the question, the log and Tools stay in view, and
/// Hide leaves one button, Show the window, in the panel.
#[test]
fn windows_leave_the_panel_free() {
    let dir = TempDir::new("attack-window");
    for size in [SMALL, LARGE] {
        let mut app = layout_app_sized(&dir.0, size);
        pickable(&mut app);
        let start = setup(&app, First::Me, 1);
        send(&mut app, UiCommand::Start(start));
        updates(&mut app, 3);
        mr3_search(&mut app, 3, CROSS_GUILD_TOP);
        updates(&mut app, 4);
        let window = rect_of::<PopUpWindow>(&mut app);
        let right = rect_of::<optcg_app::RightPart>(&mut app);
        let question = rect_of::<Banner>(&mut app);
        assert!(window.max.x <= right.min.x + 0.5, "{size}: the window {window:?} stops where the panel begins {right:?}");
        assert!(window.min.x >= 0.0 && window.min.y >= 0.0 && window.max.y <= size.y as f32, "{size}: in the window");
        assert!(question.min.x >= right.min.x, "{size}: the question is in view");
        let hide = {
            let mut q = app.world_mut().query::<(Entity, &Text)>();
            q.iter(app.world()).find(|(_, t)| t.0 == "Hide").map(|(e, _)| e).expect("Hide")
        };
        let at = reachable(&mut app, hide);
        click_at(&mut app, at);
        updates(&mut app, 3);
        assert!(play(&app).popup_is_hidden());
        assert!(all_of::<PopUpWindow>(&mut app).is_empty(), "{size}: the window is gone");
        let show = {
            let mut q = app.world_mut().query::<(Entity, &Text)>();
            q.iter(app.world()).find(|(_, t)| t.0 == "Show the window").map(|(e, _)| e).expect("Show the window")
        };
        let r = rect(&app, show);
        assert!(r.min.x >= right.min.x && r.max.x <= right.max.x, "{size}: the button is in the panel");
    }
}

fn all_of<C: Component>(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    q.iter(app.world()).collect()
}

/// A replay's bar lies flat over the top of the mats, as wide as they are, and pushes them down:
/// it covers no card.
#[test]
fn the_replay_bar_pushes_the_mats_down() {
    let dir = TempDir::new("attack-replay");
    for size in [SMALL, LARGE] {
        let layout = layout_app_sized(&dir.0, size);
        let mut app = replay_in(layout, |_| {});
        updates(&mut app, 6);
        let bar = rect_of::<ReplayBar>(&mut app);
        let mats = rect_of::<optcg_app::Mats>(&mut app);
        assert!(bar.height() > 20.0 && bar.height() < 140.0, "{size}: a flat bar, {} tall", bar.height());
        assert!((bar.min.x - mats.min.x).abs() <= 1.0 && (bar.width() - mats.width()).abs() <= 1.0, "{size}: as wide as the mats");
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        let nodes: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
        for e in nodes {
            let r = rect(&app, e);
            let i = bar.intersect(r);
            assert!(i.width() <= 1.0 || i.height() <= 1.0, "{size}: the bar covers a card {r:?}");
        }
        let mat = {
            let mut q = app.world_mut().query::<(Entity, &optcg_app::Mat)>();
            q.iter(app.world()).find(|(_, m)| m.0 == optcg_app::Whose::Bots).map(|(e, _)| e).expect("a mat")
        };
        assert!(rect(&app, mat).min.y >= bar.max.y - 1.0, "{size}: the mats begin under the bar");
    }
}
