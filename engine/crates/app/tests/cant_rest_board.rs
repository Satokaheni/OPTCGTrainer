//! The mark of a card that can't be rested (wave 4, `CardBox.cant_rest`): a round symbol of its own on
//! the card, apart from "Can't attack", and its words in the reader. The table is the screenshot's
//! (`positions::session("cantrest")`): OP14-033 Perona played, so their Characters carry the mark.

mod common;

#[path = "../src/positions.rs"]
#[allow(dead_code)]
mod positions;

use bevy::prelude::*;
use common::*;
use optcg_app::{BannerCard, CardNode, CardReader, Pointed, Status, StatusBadge, UiCommand};
use optcg_play::session::First;

fn app_with_the_table(size: UVec2) -> (App, TempDir) {
    let dir = TempDir::new("cant-rest-board");
    let mut app = layout_app_sized(&dir.0, size);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    let db = app.world().resource::<optcg_app::Library>().sets.named("1.46b").expect("1.46b loads");
    play_mut(&mut app).session = positions::session(db, "cantrest").expect("the position");
    play_mut(&mut app).speed = optcg_app::BotSpeed::Step;
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    (app, dir)
}

fn under_slot(app: &App, badge: Entity, card: Entity) -> bool {
    let slot = app.world().get::<ChildOf>(card).expect("a slot").parent();
    under(app, badge, slot)
}

fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let all: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
    all.into_iter().filter(|(e, _)| under(app, *e, root)).map(|(_, t)| t).collect()
}

#[test]
fn a_card_that_cannot_be_rested_has_a_mark_of_its_own_and_the_reader_says_what_it_means() {
    for size in [UVec2::new(1280, 800), UVec2::new(1600, 1000)] {
        let (mut app, _dir) = app_with_the_table(size);
        let board = play(&app).session.board(false);
        let marked: Vec<_> = board.opp.characters.iter().filter(|c| c.cant_rest).collect();
        assert!(!marked.is_empty(), "{size}: Perona marked a Character");
        assert!(marked.iter().all(|c| !c.cant_attack), "{size}: its own mark, not the other");
        let mut q = app.world_mut().query_filtered::<(Entity, &CardNode), Without<BannerCard>>();
        let cards: Vec<(Entity, Option<optcg_core::Uid>)> = q.iter(app.world()).map(|(e, c)| (e, c.uid)).collect();
        let mut q = app.world_mut().query::<(Entity, &StatusBadge)>();
        let badges: Vec<(Entity, Status)> = q.iter(app.world()).map(|(e, b)| (e, b.0)).collect();
        for (card, uid) in &cards {
            let want = uid.and_then(|u| board.find(u)).is_some_and(|b| b.cant_rest);
            let has = badges.iter().any(|(b, s)| *s == Status::CantRest && under_slot(&app, *b, *card));
            assert_eq!(has, want, "{size}: card {uid:?}");
        }
        let (card, uid) = cards.iter().find(|(_, u)| u.is_some_and(|u| board.find(u).is_some_and(|b| b.cant_rest))).copied().expect("a marked card");
        let drawn = board.find(uid.expect("a uid")).expect("drawn");
        send(&mut app, UiCommand::Read(Pointed { card: drawn.card, uid }));
        app.update();
        let reader = one::<CardReader>(&mut app);
        let words = texts_under(&mut app, reader);
        let said = "Can't be rested: an effect stops this card being rested, so it can't attack or block and no effect can rest it.";
        assert!(words.iter().any(|w| w == said), "{size}: the reader says {said:?}: {words:?}");
        let _ = card;
    }
}
