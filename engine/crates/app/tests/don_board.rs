//! Choosing single DON!! cards on the board (ruling R74): the piles of the cost area and the DON!!
//! badges that an effect may take from light up, a click on one chooses one DON!!, the banner says
//! how many are left, and a held DON!! is a pile of its own. Every click is a real pointer click.
//! The positions are the ones of the screenshots (`optcg_app::positions`), wave 2's cards.

mod common;

/// The tables of the screenshots, included as they are.
#[path = "../src/positions.rs"]
#[allow(dead_code)]
mod positions;

use std::collections::BTreeSet;
use std::time::Duration;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    CardNode, ChosenDon, CostDon, DonTarget, HeldDon, Mat, MoveSpot, OptionButton, StepText,
    UiCommand, Whose,
};
use optcg_core::{DonSpot, Seat};
use optcg_play::session::{First, Session};

struct Table {
    app: App,
    _dir: TempDir,
}

fn table_in(size: UVec2, name: &str) -> Table {
    let dir = TempDir::new(&format!("don-board-{name}"));
    let mut app = layout_app_sized(&dir.0, size);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    let mut table = Table { app, _dir: dir };
    table.set(name);
    table
}

fn table(name: &str) -> Table {
    table_in(UVec2::new(1280, 800), name)
}

impl Table {
    fn db(&self) -> std::sync::Arc<optcg_cards::CardDb> {
        self.app
            .world()
            .resource::<optcg_app::Library>()
            .sets
            .named("1.46b")
            .expect("1.46b loads")
    }

    fn set(&mut self, name: &str) {
        let session = positions::session(self.db(), name).expect("a position");
        self.put(session);
    }

    fn put(&mut self, session: Session) {
        play_mut(&mut self.app).session = session;
        play_mut(&mut self.app).speed = optcg_app::BotSpeed::Step;
        play_mut(&mut self.app).dirty = true;
        updates(&mut self.app, 3);
    }

    fn board(&self) -> optcg_play::board::Board {
        play(&self.app).session.board(false)
    }

    /// The step line on the banner.
    fn words(&mut self) -> Option<String> {
        let mut q = self.app.world_mut().query_filtered::<&Text, With<StepText>>();
        q.iter(self.app.world()).next().map(|t| t.0.clone())
    }

    fn lit(&mut self) -> Vec<(Entity, DonSpot)> {
        let mut q = self.app.world_mut().query::<(Entity, &DonTarget)>();
        q.iter(self.app.world()).map(|(e, t)| (e, t.0)).collect()
    }

    fn lit_spots(&mut self) -> BTreeSet<String> {
        self.lit().into_iter().map(|(_, s)| format!("{s:?}")).collect()
    }

    /// The kinds the engine offers now, in the same words.
    fn offered(&self) -> BTreeSet<String> {
        let board = self.board();
        board
            .me
            .don_picks
            .iter()
            .chain(&board.opp.don_picks)
            .map(|p| format!("{:?}", p.spot))
            .collect()
    }

    fn buttons(&mut self) -> Vec<String> {
        let mut q = self.app.world_mut().query_filtered::<Entity, With<OptionButton>>();
        let all: Vec<Entity> = q.iter(self.app.world()).collect();
        let mut out = Vec::new();
        for button in all {
            let mut texts = self.app.world_mut().query::<(Entity, &Text)>();
            let found: Vec<(Entity, String)> =
                texts.iter(self.app.world()).map(|(e, t)| (e, t.0.clone())).collect();
            out.extend(found.into_iter().filter(|(e, _)| under(&self.app, *e, button)).map(|(_, t)| t));
        }
        out
    }

    /// A point of `entity` the mouse reaches, found over the box a turned card fills.
    fn point_on(&mut self, entity: Entity) -> Vec2 {
        let r = rect(&self.app, entity);
        let (c, half) = (r.center(), r.width().max(r.height()) / 2.0);
        for iy in 0..16 {
            for ix in 0..16 {
                let at = c - Vec2::splat(half) + Vec2::splat(2.0 * half) * Vec2::new(ix as f32, iy as f32) / 15.0;
                if reaches(&mut self.app, at, entity) {
                    return at;
                }
            }
        }
        panic!("no point of {r:?} reaches the box");
    }

    /// A real click on the last lit box of `spot`, the one a fan shows whole.
    fn click(&mut self, spot: DonSpot) {
        let mut boxes: Vec<Entity> =
            self.lit().into_iter().filter(|(_, s)| *s == spot).map(|(e, _)| e).collect();
        assert!(!boxes.is_empty(), "{spot:?} is lit: {:?}", self.lit_spots());
        boxes.sort_by(|a, b| {
            let (a, b) = (rect(&self.app, *a), rect(&self.app, *b));
            (a.min.x, a.min.y).partial_cmp(&(b.min.x, b.min.y)).expect("placed")
        });
        let target = if self.board().me.don_picks.iter().any(|p| p.spot == spot)
            || !matches!(spot, DonSpot::Given(_))
        {
            *boxes.last().expect("a box")
        } else {
            boxes[0]
        };
        let at = self.point_on(target);
        click_at(&mut self.app, at);
        updates(&mut self.app, 2);
    }
}

fn mine(held: bool, rested: bool) -> DonSpot {
    if rested {
        DonSpot::Rested { seat: Seat::P0, held }
    } else {
        DonSpot::Active { seat: Seat::P0, held }
    }
}

fn cost_dons(app: &mut App) -> Vec<(Entity, bool, bool, bool)> {
    let mut q = app.world_mut().query::<(Entity, &CostDon, Has<DonTarget>)>();
    q.iter(app.world()).map(|(e, c, lit)| (e, c.rested, c.held, lit)).collect()
}

fn chosen_dons(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, With<ChosenDon>>();
    q.iter(app.world()).collect()
}

/// Every kind the engine offers is lit, and every lit box is of a kind it offers; of the DON!! of
/// a lit kind in a cost area, every card is lit, and none of another.
fn check_lit(t: &mut Table) {
    assert_eq!(t.lit_spots(), t.offered(), "what is lit is what can be chosen");
    let board = t.board();
    for (whose, side) in [(Whose::Mine, &board.me), (Whose::Bots, &board.opp)] {
        let seat = if whose == Whose::Mine { Seat::P0 } else { Seat::P1 };
        let lit: BTreeSet<String> = t.lit().into_iter().map(|(_, s)| format!("{s:?}")).collect();
        let wants = |rested: bool, held: bool| {
            let spot = if rested {
                DonSpot::Rested { seat, held }
            } else {
                DonSpot::Active { seat, held }
            };
            lit.contains(&format!("{spot:?}"))
        };
        let (ha, hr) = (side_held(side).0, side_held(side).1);
        let sizes = [
            (false, false, side.don_active - ha),
            (false, true, ha),
            (true, false, side.don_rested - hr),
            (true, true, hr),
        ];
        let chosen = chosen_dons(&mut t.app);
        let mut mat_cards: Vec<(bool, bool, bool, bool)> = Vec::new();
        for (e, rested, held, lit_card) in cost_dons(&mut t.app) {
            if mat_of(&t.app, e) == whose {
                mat_cards.push((rested, held, lit_card, chosen.contains(&e)));
            }
        }
        for (rested, held, n) in sizes {
            let there = mat_cards.iter().filter(|c| (c.0, c.1) == (rested, held)).count();
            assert_eq!(there, usize::from(n), "{whose:?} pile {rested} {held}");
            let lit_there = mat_cards.iter().filter(|c| (c.0, c.1) == (rested, held) && c.2).count();
            let chosen_there = mat_cards.iter().filter(|c| (c.0, c.1) == (rested, held) && c.3).count();
            assert!(
                mat_cards.iter().all(|c| !(c.2 && c.3)),
                "a chosen DON!! is not lit"
            );
            let should = if wants(rested, held) { usize::from(n) - chosen_there } else { 0 };
            assert_eq!(lit_there, should, "{whose:?} pile rested {rested} held {held}: lit as it can be chosen");
        }
    }
}

fn side_held(side: &optcg_play::board::SideBoard) -> (u8, u8) {
    (side.don_held_active, side.don_held_rested)
}

fn mat_of(app: &App, entity: Entity) -> Whose {
    let mut at = entity;
    loop {
        if let Some(m) = app.world().get::<Mat>(at) {
            return m.0;
        }
        at = app.world().get::<ChildOf>(at).expect("on a mat").parent();
    }
}

#[test]
fn what_is_lit_is_what_the_engine_offers_in_every_position() {
    for name in ["pay", "pay-left", "opponent", "badge", "held"] {
        let mut t = table(name);
        check_lit(&mut t);
        if name == "held" {
            assert!(t.lit().is_empty(), "no choice, no light");
        } else {
            assert!(!t.lit().is_empty(), "{name} lights something");
        }
    }
}

#[test]
fn paying_two_don_is_two_clicks_and_the_middle_counts_them_down() {
    let mut t = table("pay");
    let before = t.board();
    assert!(t.words().expect("a step line").ends_with("choose 2 DON!! to return to your DON!! deck. 2\u{a0}left."), "{:?}", t.words());
    assert!(t.buttons().iter().any(|b| b == "Don't use it"), "before the first there is a way out: {:?}", t.buttons());
    assert!(
        !t.buttons().iter().any(|b| b.starts_with("Return")),
        "the DON!! are chosen on the board, not by button: {:?}",
        t.buttons()
    );
    let serial = serial(&t.app);
    t.click(mine(false, false));
    assert_eq!(serial_of(&t), serial + 1, "one click is one move");
    let after = t.board();
    assert_eq!(after.me.don_active, before.me.don_active - 1);
    assert_eq!(after.me.don_deck, before.me.don_deck + 1);
    assert!(t.words().expect("still the step").ends_with("1\u{a0}left."), "{:?}", t.words());
    assert!(
        !t.buttons().iter().any(|b| b == "Don't use it"),
        "after the first there is no way back, and nothing offers one: {:?}",
        t.buttons()
    );
    check_lit(&mut t);
    let leader_before = t.board().me.leader.don;
    let badge = t.lit().into_iter().find(|(_, s)| matches!(s, DonSpot::Given(_))).expect("a badge is lit").1;
    t.click(badge);
    assert_eq!(serial_of(&t), serial + 2);
    let done = t.board();
    assert_eq!(done.me.don_deck, before.me.don_deck + 2);
    assert_eq!(
        done.me.leader.don + done.me.characters.iter().map(|c| c.don).sum::<u8>(),
        leader_before + before.me.characters.iter().map(|c| c.don).sum::<u8>() - 1,
        "the second DON!! came off a card"
    );
    assert!(t.lit().is_empty(), "the price is paid: nothing is lit");
    assert!(
        !t.words().unwrap_or_default().contains("return 2 DON!!"),
        "the step is over: {:?}",
        t.words()
    );
}

fn serial_of(t: &Table) -> u64 {
    serial(&t.app)
}

#[test]
fn a_lit_pile_of_one_don_takes_its_click_and_then_goes() {
    let mut t = table("pay");
    let db = t.db();
    let s = positions::moment(db, ["OP09-042", "OP17-039"], &["ST26-003"], (4, 0, 6), (0, 0), &["Play Nico Robin"]);
    t.put(s);
    let board = t.board();
    assert_eq!((board.me.don_active, board.me.don_rested), (1, 3));
    check_lit(&mut t);
    let active: Vec<_> = cost_dons(&mut t.app).into_iter().filter(|c| !c.1 && c.3).collect();
    assert_eq!(active.len(), 1, "one DON!! in the pile, one lit card");
    t.click(mine(false, false));
    let after = t.board();
    assert_eq!((after.me.don_active, after.me.don_rested), (0, 3));
    assert!(
        t.offered().iter().all(|s| s.contains("Rested")),
        "an empty pile offers nothing: {:?}",
        t.offered()
    );
    check_lit(&mut t);
}

#[test]
fn ten_in_one_pile_are_all_lit_and_each_click_takes_one() {
    let mut t = table("pay");
    let db = t.db();
    let s = positions::moment(db, ["ST05-011", "OP17-039"], &[], (10, 0, 0), (0, 0), &["Use"]);
    t.put(s);
    check_lit(&mut t);
    let lit = cost_dons(&mut t.app).into_iter().filter(|c| c.3).count();
    assert_eq!(lit, 10, "every card of the pile is lit");
    for (done, left) in [(1u8, 3), (2, 2), (3, 1)] {
        t.click(mine(false, false));
        assert_eq!(t.board().me.don_active, 10 - done);
        assert!(
            t.words().expect("the step").ends_with(&format!("{left}\u{a0}left.")),
            "{:?}",
            t.words()
        );
        check_lit(&mut t);
    }
    t.click(mine(false, false));
    assert_eq!(t.board().me.don_active, 6);
    assert!(t.lit().is_empty());
}

#[test]
fn both_panels_open_and_in_a_bigger_window_every_lit_box_is_reached_by_the_pointer() {
    for size in [UVec2::new(1280, 800), UVec2::new(1600, 1000)] {
        for name in ["pay", "badge", "opponent"] {
            let mut t = table_in(size, name);
            play_mut(&mut t.app).tools_open = true;
            play_mut(&mut t.app).log_open = true;
            play_mut(&mut t.app).dirty = true;
            updates(&mut t.app, 3);
            check_lit(&mut t);
            let window = Rect::from_corners(Vec2::ZERO, size.as_vec2());
            for (e, spot) in t.lit() {
                let r = rect(&t.app, e);
                assert!(r.min.x >= window.min.x - 0.5 && r.max.x <= window.max.x + 0.5 && r.min.y >= window.min.y - 0.5 && r.max.y <= window.max.y + 0.5 || matches!(spot, DonSpot::Given(_)), "{name} {size}: {spot:?} is in the window: {r:?}");
            }
            // The last box of every lit kind is reached, and a click on it plays.
            let first = *t.lit().iter().map(|(_, s)| s).next().expect("a lit kind");
            let before = serial(&t.app);
            t.click(first);
            assert_eq!(serial(&t.app), before + 1, "{name} at {size}: the click played one move");
        }
    }
}

#[test]
fn a_held_don_is_a_pile_of_its_own_with_a_mark_and_words_on_hover() {
    let mut t = table("held");
    let board = t.board();
    assert_eq!((board.me.don_held_rested, board.opp.don_held_rested), (2, 3));
    let held: Vec<(Entity, HeldDon)> = {
        let mut q = t.app.world_mut().query::<(Entity, &HeldDon)>();
        q.iter(t.app.world()).map(|(e, h)| (e, *h)).collect()
    };
    assert_eq!(held.iter().filter(|h| h.1.mine).count(), 2);
    assert_eq!(held.iter().filter(|h| !h.1.mine).count(), 3);
    for (e, h) in &held {
        assert!(h.rested);
        let marks = t
            .app
            .world()
            .get::<Children>(*e)
            .map_or(0, |c| c.len());
        assert_eq!(marks, 1, "a held card carries one mark");
    }
    // Mine: the held cards come after the free rested ones, so they are a pile of their own.
    let mut mine_rested: Vec<(f32, bool)> = cost_dons(&mut t.app)
        .into_iter()
        .filter(|c| c.1 && mat_of(&t.app, c.0) == Whose::Mine)
        .map(|c| (rect(&t.app, c.0).min.x, c.2))
        .collect();
    mine_rested.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("placed"));
    assert_eq!(
        mine_rested.iter().map(|c| c.1).collect::<Vec<_>>(),
        vec![false, false, true, true],
        "free, then held"
    );
    // The pointer on a held card says what it means, in the words over the cards.
    let (card, _) = held.iter().find(|h| h.1.mine).map(|h| (h.0, h.1)).expect("a held card of mine");
    let plain = cost_words(&mut t.app, true);
    assert_eq!(plain, "4 active · 4 rested");
    let at = t.point_on(card);
    mouse(&mut t.app, at, bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    assert_eq!(cost_words(&mut t.app, true), "Stays rested next turn");
    assert_eq!(cost_words(&mut t.app, false), "3 active · 5 rested", "the bot's words stay");
    mouse(&mut t.app, Vec2::new(2.0, 2.0), bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    assert_eq!(cost_words(&mut t.app, true), plain);
    // No choice is asked, so nothing is lit or takes a click.
    check_lit(&mut t);
}

fn cost_words(app: &mut App, mine: bool) -> String {
    let mut q = app.world_mut().query::<(&optcg_app::CostWords, &Text)>();
    q.iter(app.world())
        .find(|(w, _)| w.mine == mine)
        .map(|(_, t)| t.0.clone())
        .expect("a cost area's words")
}

#[test]
fn choosing_between_the_bots_characters_and_don_lights_its_active_pile_only() {
    let mut t = table("opponent");
    check_lit(&mut t);
    let board = t.board();
    assert_eq!((board.opp.don_active, board.opp.don_rested), (3, 2));
    let lit_bot = cost_dons(&mut t.app)
        .into_iter()
        .filter(|c| c.3 && mat_of(&t.app, c.0) == Whose::Bots)
        .count();
    assert_eq!(lit_bot, 3, "the bot's three active DON!!, and not its rested ones");
    assert!(
        cost_dons(&mut t.app).into_iter().all(|c| !c.3 || mat_of(&t.app, c.0) == Whose::Bots),
        "none of mine is lit"
    );
    let serial = serial(&t.app);
    t.click(DonSpot::Active { seat: Seat::P1, held: false });
    assert_eq!(serial_of(&t), serial + 1);
    let after = t.board();
    assert_eq!(
        (after.opp.don_active, after.opp.don_rested),
        (3, 2),
        "the effect rests them when the step ends: the table is as it was"
    );
    let chosen = chosen_dons(&mut t.app);
    assert_eq!(chosen.len(), 1, "one DON!! is marked chosen");
    assert_eq!(mat_of(&t.app, chosen[0]), Whose::Bots);
    let lit_now = cost_dons(&mut t.app).into_iter().filter(|c| c.3).count();
    assert_eq!(lit_now, 2, "two of the three can still be chosen");
    check_lit(&mut t);
    let at = t.point_on(chosen[0]);
    click_at(&mut t.app, at);
    updates(&mut t.app, 2);
    assert_eq!(serial_of(&t), serial + 1, "a chosen DON!! takes no click");
    t.click(DonSpot::Active { seat: Seat::P1, held: false });
    assert_eq!(serial_of(&t), serial + 2);
    let done = t.board();
    assert_eq!((done.opp.don_active, done.opp.don_rested), (1, 4), "both are rested at the end");
    assert!(chosen_dons(&mut t.app).is_empty(), "nothing stays marked");
    check_lit(&mut t);
}

#[test]
fn nothing_shows_more_with_show_everything_on() {
    for name in ["pay", "opponent"] {
        let mut t = table(name);
        let (words, lit) = (t.words(), t.lit_spots());
        send(&mut t.app, UiCommand::ToggleShowAll);
        updates(&mut t.app, 3);
        assert_eq!(t.words(), words, "{name}: the words");
        assert_eq!(t.lit_spots(), lit, "{name}: what is lit");
    }
}


/// The app's clock moves `ms` milliseconds in each update.
fn tick(t: &mut Table, ms: u64) {
    t.app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(ms)));
}

impl Table {
    /// The leftmost lit box of `spot`: a fan never moves its start, so a point on it stays on a
    /// lit card of the pile after a DON!! leaves it.
    fn start_of(&mut self, spot: DonSpot) -> Vec2 {
        let mut boxes: Vec<(Entity, Rect)> = self
            .lit()
            .into_iter()
            .filter(|(_, s)| *s == spot)
            .map(|(e, _)| (e, rect(&self.app, e)))
            .collect();
        boxes.sort_by(|a, b| a.1.min.x.partial_cmp(&b.1.min.x).expect("placed"));
        let first = boxes.first().expect("a lit pile").0;
        self.point_on(first)
    }

    fn advance(&mut self, updates_n: usize) {
        updates(&mut self.app, updates_n);
    }
}

#[test]
fn a_double_click_pays_one_don_and_slower_clicks_each_pay_one() {
    let mut t = table("pay");
    let db = t.db();
    let s = positions::moment(db, ["ST05-011", "OP17-039"], &[], (10, 0, 0), (0, 0), &["Use"]);
    t.put(s);
    let at = t.start_of(mine(false, false));
    tick(&mut t, 10);
    let before = serial(&t.app);
    click_at(&mut t.app, at);
    click_at(&mut t.app, at);
    assert_eq!(serial(&t.app), before + 1, "two clicks 40 ms apart pay one");
    assert_eq!(t.board().me.don_active, 9);
    // The words still count one pick.
    assert!(t.words().expect("a step").ends_with("3\u{a0}left."), "{:?}", t.words());
    // Well apart (300 ms), each click pays one: the price of four is paid by four.
    t.advance(30);
    tick(&mut t, 75);
    for n in 2..=4u64 {
        let at = t.start_of(mine(false, false));
        click_at(&mut t.app, at);
        assert_eq!(serial(&t.app), before + n, "the click {n} counts");
    }
    assert_eq!(t.board().me.don_active, 6);
    assert!(t.lit().is_empty(), "the price is paid");
}

#[test]
fn what_is_chosen_comes_from_the_engine() {
    let mut t = table("opponent");
    // A pick made by anything but a click on the board: the marks are the engine's.
    let (serial, index) = {
        let session = &play(&t.app).session;
        let o = session.options().into_iter().find(|o| o.label.starts_with("Rest an active DON!!")).expect("a DON!! to rest");
        (session.serial(), o.index)
    };
    play_mut(&mut t.app).session.choose(serial, index).expect("plays");
    play_mut(&mut t.app).dirty = true;
    updates(&mut t.app, 3);
    assert_eq!(chosen_dons(&mut t.app).len(), 1, "the DON!! chosen is marked");
    assert!(t.words().expect("a step").ends_with("1\u{a0}left."), "{:?}", t.words());
    check_lit(&mut t);
}

#[test]
fn a_step_of_the_opponents_don_alone_counts_down() {
    let mut t = table("dons");
    assert!(t.words().expect("a step").ends_with("2\u{a0}left."), "{:?}", t.words());
    check_lit(&mut t);
    t.click(DonSpot::Active { seat: Seat::P1, held: false });
    assert!(t.words().expect("a step").ends_with("1\u{a0}left."), "{:?}", t.words());
    assert_eq!(chosen_dons(&mut t.app).len(), 1);
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Character,
    Don,
}

/// The two Characters of the bot's that OP12-037 may rest.
fn bots_characters(t: &Table) -> Vec<optcg_core::Uid> {
    t.board().opp.characters.iter().filter(|c| !c.rested && c.actionable).filter_map(|c| c.uid).collect()
}

fn card_entity(app: &mut App, uid: optcg_core::Uid) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    q.iter(app.world()).find(|(_, c)| c.uid == Some(uid)).map(|(e, _)| e).expect("the card is drawn")
}

fn spot_button(t: &mut Table, starts: &str) -> Entity {
    let spot = {
        let mut q = t.app.world_mut().query_filtered::<Entity, With<MoveSpot>>();
        q.iter(t.app.world()).next().expect("the moves spot is open")
    };
    let mut q = t.app.world_mut().query_filtered::<Entity, With<OptionButton>>();
    let buttons: Vec<Entity> = q.iter(t.app.world()).collect();
    for b in buttons {
        if !under(&t.app, b, spot) {
            continue;
        }
        let mut texts = t.app.world_mut().query::<(Entity, &Text)>();
        let found: Vec<(Entity, String)> = texts.iter(t.app.world()).map(|(e, x)| (e, x.0.clone())).collect();
        if found.iter().any(|(e, x)| under(&t.app, *e, b) && x.starts_with(starts)) {
            return b;
        }
    }
    panic!("no button {starts:?} in the spot");
}

/// Plays one pick of `kind` by real clicks: a Character by its click and the button in the moves
/// spot, a DON!! by one click.
fn pick(t: &mut Table, kind: Kind) {
    match kind {
        Kind::Character => {
            let uid = bots_characters(t)[0];
            let card = card_entity(&mut t.app, uid);
            let at = t.point_on(card);
            click_at(&mut t.app, at);
            updates(&mut t.app, 2);
            let button = spot_button(t, "Rest");
            let at = t.point_on(button);
            click_at(&mut t.app, at);
        }
        Kind::Don => t.click(DonSpot::Active { seat: Seat::P1, held: false }),
    }
    updates(&mut t.app, 3);
}

#[test]
fn characters_or_don_are_picked_one_at_a_time_in_every_order_to_the_end() {
    for order in [
        [Kind::Character, Kind::Don],
        [Kind::Don, Kind::Character],
        [Kind::Character, Kind::Character],
        [Kind::Don, Kind::Don],
    ] {
        let mut t = table("opponent");
        tick(&mut t, 100);
        assert!(play(&t.app).session.board(false).many.is_none(), "{order:?}: nothing to select and send");
        let serial0 = serial(&t.app);
        let mut taken = 0;
        for (n, kind) in order.into_iter().enumerate() {
            pick(&mut t, kind);
            taken += 1;
            assert_eq!(serial(&t.app), serial0 + taken, "{order:?}: the pick {n} is one move");
            if n == 0 {
                assert!(t.board().step.is_some(), "{order:?}: one pick doesn't end the step");
                assert!(
                    play(&t.app).session.options().iter().any(|o| o.label == "Done choosing"),
                    "{order:?}: it can still be ended"
                );
            }
        }
        let board = t.board();
        assert!(board.step.is_none(), "{order:?}: two picks end the step");
        let rested_chars = board.opp.characters.iter().filter(|c| c.rested).count();
        let don_rested = board.opp.don_rested;
        let by_kind = order.iter().filter(|k| matches!(k, Kind::Character)).count();
        assert_eq!(rested_chars, 1 + by_kind, "{order:?}: the Characters rested (one was already)");
        assert_eq!(don_rested, 2 + (2 - by_kind) as u8, "{order:?}: the DON!! rested (two were already)");
    }
}

#[test]
fn a_don_click_leaves_a_selected_character_selected() {
    let mut t = table("opponent");
    tick(&mut t, 100);
    let uid = bots_characters(&t)[0];
    let card = card_entity(&mut t.app, uid);
    let at = t.point_on(card);
    click_at(&mut t.app, at);
    updates(&mut t.app, 2);
    assert_eq!(play(&t.app).selected, Some(uid), "the Character is selected");
    t.click(DonSpot::Active { seat: Seat::P1, held: false });
    updates(&mut t.app, 2);
    assert_eq!(play(&t.app).selected, Some(uid), "and stays selected after a DON!!");
    let button = spot_button(&mut t, "Rest");
    let at = t.point_on(button);
    click_at(&mut t.app, at);
    updates(&mut t.app, 3);
    assert!(t.board().step.is_none(), "its button was the second pick");
    assert_eq!(play(&t.app).selected, None, "a move that is a card's own drops it");
}


fn outline_of(app: &mut App, uid: optcg_core::Uid) -> Outline {
    let mut q = app.world_mut().query::<(&CardNode, &Outline)>();
    let found = q.iter(app.world()).find(|(c, _)| c.uid == Some(uid)).map(|(_, o)| *o);
    found.expect("the card is drawn")
}

#[test]
fn a_character_chosen_in_a_mixed_step_is_marked_until_the_step_ends() {
    let mut t = table("opponent");
    tick(&mut t, 100);
    let [first, second] = <[optcg_core::Uid; 2]>::try_from(bots_characters(&t)).expect("two Characters");
    assert_ne!(outline_of(&mut t.app, first).color, optcg_app::style::PICKED);
    pick(&mut t, Kind::Character);
    let board = t.board();
    assert_eq!(board.cards_chosen, [first]);
    assert_eq!(outline_of(&mut t.app, first).color, optcg_app::style::PICKED, "the chosen Character is pink");
    assert_ne!(outline_of(&mut t.app, second).color, optcg_app::style::PICKED, "the other is not");
    assert!(
        !play(&t.app).session.options().iter().any(|o| o.card == Some(first)),
        "and it can't be chosen again"
    );
    assert!(t.words().expect("a step").ends_with("1\u{a0}left."), "{:?}", t.words());
    // The step ends with the second pick, and nothing stays pink.
    pick(&mut t, Kind::Don);
    assert!(t.board().cards_chosen.is_empty());
    assert_ne!(outline_of(&mut t.app, first).color, optcg_app::style::PICKED);
}
