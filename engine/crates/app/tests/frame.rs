//! The playing page's frame: the left part, the mats and the right part, and the mats themselves.
//! The scales and widths are tested where they are made (`frame.rs`); here the laid-out page is.

mod common;

use std::collections::HashSet;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    CardNode, CostDon, EmptyPlace, LeftPart, Mat, Mats, RightPart, UiCommand, Whose, Zone, ZoneName,
};
use optcg_core::Seat;
use optcg_play::session::First;

const FILLER: &str = "OP17-045";
const BLOCKER: &str = "OP17-046";

const SMALL: UVec2 = UVec2::new(1280, 800);
const LARGE: UVec2 = UVec2::new(1600, 1000);

fn built(dir: &std::path::Path, size: UVec2, build: impl FnOnce(optcg_core::testing::Scenario) -> optcg_core::testing::Scenario) -> App {
    let mut app = layout_app_sized(dir, size);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    put_in_position(&mut app, build);
    updates(&mut app, 3);
    app
}

fn mat_of(app: &mut App, whose: Whose) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Mat)>();
    q.iter(app.world()).find(|(_, m)| m.0 == whose).map(|(e, _)| e).expect("a mat")
}

fn zone(app: &mut App, whose: Whose, name: ZoneName) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Zone)>();
    q.iter(app.world())
        .find(|(_, z)| z.whose == whose && z.name == name)
        .map(|(e, _)| e)
        .expect("a zone")
}

fn zone_rect(app: &mut App, whose: Whose, name: ZoneName) -> Rect {
    let e = zone(app, whose, name);
    rect(app, e)
}

fn mat_rect(app: &mut App, whose: Whose) -> Rect {
    let e = mat_of(app, whose);
    rect(app, e)
}

fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    q.iter(app.world())
        .filter(|(e, _)| under(app, *e, root))
        .map(|(_, t)| t.0.clone())
        .collect()
}

/// The page's three parts lie side by side at 1280×800 and 1600×1000: the left one 230 and 288
/// points wide, the right one 318 and 398, and the mats between them.
#[test]
fn three_parts_side_by_side() {
    let dir = TempDir::new("frame-parts");
    for (size, left, right) in [(SMALL, 230.0, 318.0), (LARGE, 288.0, 398.0)] {
        let mut app = built(&dir.0, size, |s| s);
        let (l, m, r) = (
            rect_of::<LeftPart>(&mut app),
            rect_of::<Mats>(&mut app),
            rect_of::<RightPart>(&mut app),
        );
        assert_eq!(l.width(), left, "{size}: the left part");
        assert_eq!(r.width(), right, "{size}: the right part");
        assert!(l.max.x <= m.min.x + 0.5 && m.max.x <= r.min.x + 0.5, "{size}: side by side: {l:?} {m:?} {r:?}");
        assert_eq!(r.max.x, size.x as f32, "{size}: the right part ends at the window's edge");
        assert!(m.min.y >= 0.0 && m.max.y <= size.y as f32, "{size}: the mats are in the window");
    }
}

/// The mats' cards at 1280×800 are 82×113 or larger, where they were 75×104.
#[test]
fn the_mats_cards_are_larger_than_before() {
    let dir = TempDir::new("frame-cards");
    let mut app = built(&dir.0, SMALL, |s| s.field(Seat::P0, &[FILLER; 3]));
    let leader = {
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        let mine = mat_of(&mut app, Whose::Mine);
        q.iter(app.world())
            .find(|(e, n)| n.uid.is_some() && under(&app, *e, mine))
            .map(|(e, _)| e)
            .expect("a card of mine on the mat")
    };
    let r = rect(&app, leader);
    assert!(r.width() >= 82.0 && r.height() >= 113.0, "a card of mine is {}×{}", r.width(), r.height());
}

/// Mine: the Deck and the Trash share a left edge and the Deck is one row up. The AI's mat is
/// mine turned half a turn: its Trash is at the top left and its Deck is directly under it.
#[test]
fn the_deck_is_right_above_the_trash() {
    let dir = TempDir::new("frame-deck");
    for size in [SMALL, LARGE] {
        let mut app = built(&dir.0, size, |s| {
            s.trash(Seat::P0, &[FILLER; 2]).trash(Seat::P1, &[FILLER; 2])
        });
        for whose in [Whose::Mine, Whose::Bots] {
            let deck = zone_rect(&mut app, whose, ZoneName::Deck);
            let trash = zone_rect(&mut app, whose, ZoneName::Trash);
            let mat = mat_rect(&mut app, whose);
            assert!((deck.min.x - trash.min.x).abs() <= 1.0, "{size} {whose:?}: one left edge: {deck:?} {trash:?}");
            assert!((deck.width() - trash.width()).abs() <= 1.0, "{size} {whose:?}: one width");
            match whose {
                Whose::Mine => {
                    assert!(deck.max.y <= trash.min.y + 1.0, "{size}: my Deck is above my Trash");
                    assert!(trash.max.x >= mat.max.x - 12.0, "{size}: my column is at the right edge");
                }
                Whose::Bots => {
                    assert!(trash.max.y <= deck.min.y + 1.0, "{size}: its Deck is under its Trash");
                    assert!(trash.min.x <= mat.min.x + 12.0, "{size}: its Trash is at the top left");
                    assert!(trash.min.y <= mat.min.y + 12.0, "{size}: its Trash is at the top");
                }
            }
        }
    }
}

/// Five rested Characters and ten DON!! fit, on both mats, in both windows: every card lies in its
/// mat and in the window, and no two Characters cover each other.
#[test]
fn five_rested_characters_and_ten_don_fit() {
    let dir = TempDir::new("frame-full");
    for size in [SMALL, LARGE] {
        let mut app = built(&dir.0, size, |s| {
            s.rested_field(Seat::P0, &[BLOCKER; 5])
                .rested_field(Seat::P1, &[BLOCKER; 5])
                .don(Seat::P0, 5, 5, 0)
                .don(Seat::P1, 5, 5, 0)
        });
        let window = Rect::from_corners(Vec2::ZERO, size.as_vec2());
        for whose in [Whose::Mine, Whose::Bots] {
            let mat = mat_of(&mut app, whose);
            let mat_rect = rect(&app, mat);
            let mut cards = Vec::new();
            let mut q = app.world_mut().query::<(Entity, &CardNode)>();
            let nodes: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
            for e in nodes {
                if under(&app, e, mat) {
                    cards.push(e);
                }
            }
            assert!(cards.len() >= 6, "{size} {whose:?}: {} cards on the mat", cards.len());
            let dons: Vec<Entity> = {
                let mut q = app.world_mut().query_filtered::<Entity, With<CostDon>>();
                q.iter(app.world()).filter(|e| under(&app, *e, mat)).collect()
            };
            assert_eq!(dons.len(), 10, "{size} {whose:?}: ten DON!!");
            for e in cards.iter().chain(&dons) {
                let r = rect(&app, *e);
                assert!(
                    r.min.x >= mat_rect.min.x - 1.0 && r.max.x <= mat_rect.max.x + 1.0,
                    "{size} {whose:?}: a card {r:?} lies in the mat {mat_rect:?}"
                );
                assert!(r.min.y >= window.min.y && r.max.y <= window.max.y, "{size} {whose:?}: in the window");
            }
            let row = zone_rect(&mut app, whose, ZoneName::Characters);
            let characters: Vec<Rect> = cards
                .iter()
                .map(|e| rect(&app, *e))
                .filter(|r| row.contains(r.center()))
                .collect();
            assert_eq!(characters.len(), 5, "{size} {whose:?}: five Characters in their row");
            for (i, a) in characters.iter().enumerate() {
                for b in &characters[i + 1..] {
                    let (w, h) = (a.intersect(*b).width(), a.intersect(*b).height());
                    assert!(w <= 1.0 || h <= 1.0, "{size} {whose:?}: two Characters cover each other");
                }
            }
        }
    }
}

/// An empty Character place, the Stage and the Trash show a faint outline and their name while
/// they are empty. Where a card lies there is none, and nothing else has one.
#[test]
fn empty_places_have_a_faint_name() {
    let dir = TempDir::new("frame-empty");
    let mut app = built(&dir.0, SMALL, |s| s);
    let places: Vec<(Entity, ZoneName)> = {
        let mut q = app.world_mut().query::<(Entity, &EmptyPlace)>();
        q.iter(app.world()).map(|(e, p)| (e, p.0)).collect()
    };
    let count = |name: ZoneName| places.iter().filter(|(_, n)| *n == name).count();
    assert_eq!(count(ZoneName::Characters), 10, "five empty Character places on each mat");
    assert_eq!(count(ZoneName::Stage), 2);
    assert_eq!(count(ZoneName::Trash), 2);
    assert_eq!(places.len(), 14, "nothing else has an outline");
    for (e, name) in &places {
        let words = match name {
            ZoneName::Characters => "Character",
            ZoneName::Stage => "Stage",
            _ => "Trash",
        };
        assert!(texts_under(&mut app, *e).iter().any(|t| t == words), "{name:?} says its name");
    }

    // With two Characters, a Stage and a Trash card on my mat, those places are gone.
    let mut app = built(&dir.0, SMALL, |s| {
        s.field(Seat::P0, &[FILLER; 2]).trash(Seat::P0, &[FILLER]).trash(Seat::P1, &[FILLER])
    });
    let mine = mat_of(&mut app, Whose::Mine);
    let places: Vec<(Entity, ZoneName)> = {
        let mut q = app.world_mut().query::<(Entity, &EmptyPlace)>();
        q.iter(app.world()).filter(|(e, _)| under(&app, *e, mine)).map(|(e, p)| (e, p.0)).collect()
    };
    let n = |name: ZoneName| places.iter().filter(|(_, z)| *z == name).count();
    assert_eq!((n(ZoneName::Characters), n(ZoneName::Stage), n(ZoneName::Trash)), (3, 1, 0));
    let cards: Vec<Rect> = {
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        q.iter(app.world()).filter(|(e, _)| under(&app, *e, mine)).map(|(e, _)| rect(&app, e)).collect()
    };
    for (e, _) in &places {
        let r = rect(&app, *e);
        for c in &cards {
            let i = r.intersect(*c);
            assert!(i.width() <= 1.0 || i.height() <= 1.0, "an empty place lies under a card");
        }
    }
}

/// Tools open in the panel and move nothing on the table: every card's rectangle is the same.
#[test]
fn nothing_moves_when_tools_open() {
    let dir = TempDir::new("frame-tools");
    for size in [SMALL, LARGE] {
        let mut app = built(&dir.0, size, |s| {
            s.field(Seat::P0, &[FILLER; 3]).hand(Seat::P0, &[FILLER; 6]).field(Seat::P1, &[FILLER; 2])
        });
        let before = card_rects(&mut app);
        assert!(before.len() > 10);
        send(&mut app, UiCommand::ToggleTools);
        updates(&mut app, 4);
        assert!(play(&app).tools_open);
        assert_eq!(card_rects(&mut app), before, "{size}: the cards stay where they were");
        send(&mut app, UiCommand::ToggleTools);
        updates(&mut app, 4);
        assert_eq!(card_rects(&mut app), before, "{size}: and where they were after closing");
    }
}

fn card_rects(app: &mut App) -> Vec<(Option<i32>, [i32; 4])> {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    let found: Vec<(Entity, Option<i32>)> = q.iter(app.world()).map(|(e, n)| (e, n.uid)).collect();
    let mut seen = HashSet::new();
    let mut out: Vec<(Option<i32>, [i32; 4])> = found
        .into_iter()
        .map(|(e, uid)| {
            let r = rect(app, e);
            (uid, [r.min.x.round() as i32, r.min.y.round() as i32, r.max.x.round() as i32, r.max.y.round() as i32])
        })
        .filter(|x| seen.insert((x.0, x.1)))
        .collect();
    out.sort();
    out
}
