//! An effect plays a Character from a window into my full area: I choose by the mouse which of my five
//! goes (PRB02-013 Gecko Moria, from the trash). Until 2026-12-20 the window covered them, its button
//! sent nothing, and the game was stuck there.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{CardNode, OptionButton, PopUpWindow, UiCommand};
use optcg_core::{Action, Seat, ZoneKind};
use optcg_play::session::First;

/// A point where the mouse reaches `target`, looked for over its whole rectangle.
fn reachable(app: &mut App, target: Entity) -> Option<Vec2> {
    let r = rect(app, target);
    let (c, half) = (r.center(), r.half_size());
    (-9..=9)
        .flat_map(|y| (-9..=9).map(move |x| Vec2::new(x as f32, y as f32) / 9.5))
        .map(|f| c + half * f)
        .find(|&at| reaches(app, at, target))
}

#[test]
fn i_choose_by_the_mouse_which_character_makes_room() {
    for size in [UVec2::new(1280, 800), UVec2::new(1600, 1000)] {
        let dir = TempDir::new("make-room");
        let mut built = layout_app_sized(&dir.0, size);
        let app = &mut built;
        pickable(app);
        let start = setup(app, First::Me, 1);
        send(app, UiCommand::Start(start));
        updates(app, 4);
        put_in_position_of(app, ["OP06-080", "OP17-039"], |s| {
            s.turn(5, Seat::P0)
                .hand(Seat::P0, &["PRB02-013"])
                .field(Seat::P0, &["OP07-054", "OP06-051", "OP10-052", "OP15-040"])
                .trash(Seat::P0, &["OP15-084", "OP02-060"])
                .don(Seat::P0, 10, 0, 0)
        });
        let asks_for_room = |app: &App| play(app).session.options().iter().any(|o| o.label.ends_with(" to make room"));
        for _ in 0..12 {
            if asks_for_room(app) {
                break;
            }
            let i = play(app)
                .session
                .options()
                .iter()
                .position(|o| matches!(o.action, Action::Deploy(_) | Action::Pick(_)))
                .unwrap_or(0);
            let serial = serial(app);
            send(app, UiCommand::Choose { serial, index: i });
            updates(app, 4);
        }
        assert!(asks_for_room(app), "my area is full");
        let mut windows = app.world_mut().query_filtered::<Entity, With<PopUpWindow>>();
        assert_eq!(windows.iter(app.world()).count(), 0, "{size}: nothing stands over my Characters");

        let option = play(app).session.options()[1].clone();
        let uid = option.card.expect("a Character of mine");
        let mut cards = app.world_mut().query::<(Entity, &CardNode)>();
        let nodes: Vec<Entity> = cards.iter(app.world()).filter(|(_, n)| n.uid == Some(uid)).map(|(e, _)| e).collect();
        let at = nodes.into_iter().find_map(|e| reachable(app, e)).expect("the mouse reaches the Character");
        click_at(app, at);
        updates(app, 4);
        let mut buttons = app.world_mut().query::<(Entity, &OptionButton)>();
        let button = buttons
            .iter(app.world())
            .find(|(_, b)| b.index == option.index)
            .map(|(e, _)| e)
            .expect("its button");
        let at = reachable(app, button).expect("the mouse reaches the button");
        let before = serial(app);
        click_at(app, at);
        updates(app, 4);
        assert!(serial(app) > before, "{size}: the click plays it");
        let game = play(app).session.game();
        assert!(game.zone(Seat::P0, ZoneKind::Trash).iter().any(|&(u, _)| u == uid), "the Character is in the trash");
        assert_eq!(game.zone(Seat::P0, ZoneKind::Characters).len(), 5, "and the new one has its place");
    }
}
