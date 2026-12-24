//! The warning before an Event that would do nothing (the new-pages plan, task 9b), on the playing page. A click on
//! the Event's **Play** shows it in the question with **Play it anyway** and **Don't play**; the first plays the
//! Event for nothing, the second changes nothing and writes nothing. The warning is no move of the game: the AI and
//! the training never see it.

mod common;

use std::path::Path;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    Banner, CardNode, CardPanel, DontPlayButton, Library, MyHand, OptionButton, PlayAnywayButton, RightPart, UiCommand, WarningText,
};
use optcg_core::{Action, Seat};
use optcg_play::session::{First, Waiting};

const SMALL: UVec2 = UVec2::new(1280, 800);
const LARGE: UVec2 = UVec2::new(1600, 1000);
const BUGGY: &str = "OP09-042";
const ROCKS: &str = "OP17-039";
const NEWGATE: &str = "OP02-001";
const FILLER46: &str = "OP02-060";

/// The page at `size`, on the live card set (1.46b), with a game started and replaced by `build`'s position at my
/// Main Phase (me: `leader`).
fn page(dir: &Path, size: UVec2, leader: &str, build: impl FnOnce(optcg_core::testing::Scenario) -> optcg_core::testing::Scenario) -> App {
    let mut app = layout_app_sized(dir, size);
    pickable(&mut app);
    let live = app.world().resource::<Library>().sets.named("1.46b").expect("the live set loads");
    app.world_mut().resource_mut::<Library>().db = live;
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 4);
    put_in_position_of(&mut app, [leader, ROCKS], |s| {
        build(s.turn(3, Seat::P0).deck(Seat::P0, &[FILLER46; 8]).deck(Seat::P1, &[FILLER46; 8]).life(Seat::P0, &[FILLER46; 3]).life(Seat::P1, &[FILLER46; 3]))
    });
    updates(&mut app, 3);
    app
}

fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    q.iter(app.world()).filter(|(e, _)| under(app, *e, root)).map(|(_, t)| t.0.clone()).collect()
}

fn all<C: Component>(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    q.iter(app.world()).collect()
}

fn click_on(app: &mut App, target: Entity) {
    let r = rect(app, target);
    let (c, half) = (r.center(), r.half_size());
    let at = (-4..=4)
        .flat_map(|y| (-4..=4).map(move |x| Vec2::new(x as f32, y as f32) / 4.5))
        .map(|f| c + half * f)
        .find(|&at| reaches(app, at, target))
        .unwrap_or_else(|| panic!("the mouse reaches {target:?} at {r:?}"));
    click_at(app, at);
    updates(app, 3);
}

/// Clicks my card `id` in the hand and then its **Play** in the panel, with the pointer.
fn press_play(app: &mut App, id: &str) {
    let board = play(app).session.board(false);
    let idx = app.world().resource::<Library>().db.idx(id).expect("a card");
    let uid = board.me.hand.iter().find(|b| b.card == idx).and_then(|b| b.uid).unwrap_or_else(|| panic!("{id} is in my hand"));
    let hand = one::<MyHand>(app);
    let node = {
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        let found: Vec<Entity> = q.iter(app.world()).filter(|(_, n)| n.uid == Some(uid)).map(|(e, _)| e).collect();
        found.into_iter().find(|e| under(app, *e, hand)).expect("its box in my hand")
    };
    let strip = app.world().get::<ChildOf>(node).expect("a strip").parent();
    click_on(app, strip);
    assert_eq!(play(app).selected, Some(uid), "the click selects it");
    let panel = one::<CardPanel>(app);
    let button = {
        let options = play(app).session.options();
        let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
        let found: Vec<(Entity, usize)> = q.iter(app.world()).filter(|(e, _)| under(app, *e, panel)).map(|(e, b)| (e, b.index)).collect();
        found
            .into_iter()
            .find(|(_, index)| options[*index].card == Some(uid))
            .map(|(e, _)| e)
            .expect("a Play button in the panel")
    };
    click_on(app, button);
}

fn question(app: &mut App) -> Vec<String> {
    let banner = one::<Banner>(app);
    texts_under(app, banner)
}

fn warned(app: &mut App) -> bool {
    !all::<WarningText>(app).is_empty()
}

fn saved(dir: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    files(dir).into_iter().map(|f| (f.clone(), std::fs::read(f).expect("a saved game"))).collect()
}

fn card_of(app: &App, id: &str) -> optcg_core::Uid {
    let idx = app.world().resource::<Library>().db.idx(id).expect("a card");
    play(app).session.board(false).me.hand.iter().find(|b| b.card == idx).and_then(|b| b.uid).expect("in my hand")
}

fn hand_of(app: &App, id: &str) -> usize {
    let idx = app.world().resource::<Library>().db.idx(id).expect("a card");
    play(app).session.board(false).me.hand.iter().filter(|b| b.card == idx).count()
}

/// OP08-053 under a Leader that isn't Whitebeard Pirates: the click warns first. Nothing is played, nothing saved.
#[test]
fn an_event_that_does_nothing_warns_first() {
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("warn-first");
        let mut app = page(&dir.0, size, BUGGY, |s| s.hand(Seat::P0, &["OP08-053", FILLER46]).don(Seat::P0, 10, 0, 0));
        let (before, files_before, board) = (serial(&app), saved(&dir.0), play(&app).session.board(false));
        press_play(&mut app, "OP08-053");
        assert!(warned(&mut app), "{size}: the question warns");
        let words = question(&mut app);
        assert!(
            words.iter().any(|w| w.contains("Its condition isn't met (if your Leader's type includes \"Whitebeard Pirates\")") && w.ends_with("Play it anyway?")),
            "{size}: the card's own words: {words:?}"
        );
        assert!(words.iter().any(|w| w == "Play it anyway") && words.iter().any(|w| w == "Don't play"), "{size}: both buttons: {words:?}");
        assert_eq!(serial(&app), before, "{size}: no move was made");
        assert_eq!(saved(&dir.0), files_before, "{size}: nothing was saved");
        assert_eq!(play(&app).session.board(false), board, "{size}: the table is as it was");
    }
}

/// Both buttons lie in the question, inside the right part, and the mouse reaches them.
#[test]
fn the_warning_and_its_buttons_are_in_the_question_and_in_reach() {
    let dir = TempDir::new("warn-reach");
    for size in [SMALL, LARGE] {
        let mut app = page(&dir.0, size, BUGGY, |s| s.hand(Seat::P0, &["OP18-059", FILLER46]).don(Seat::P0, 10, 0, 0));
        let first = rect_of::<Banner>(&mut app);
        press_play(&mut app, "OP18-059");
        assert!(warned(&mut app));
        assert_eq!(rect_of::<Banner>(&mut app), first, "{size}: the question stays where it was");
        let (banner, right) = (first, rect_of::<RightPart>(&mut app));
        for (name, e) in [("Play it anyway", one::<PlayAnywayButton>(&mut app)), ("Don't play", one::<DontPlayButton>(&mut app))] {
            let r = rect(&app, e);
            assert!(r.min.x >= banner.min.x - 1.0 && r.max.x <= banner.max.x + 1.0 && r.min.y >= banner.min.y - 1.0 && r.max.y <= banner.max.y + 1.0, "{size}: {name} {r:?} is inside the question {banner:?}");
            assert!(r.min.x >= right.min.x && r.max.x <= right.max.x + 0.5, "{size}: {name} is in the right part");
            assert!(reaches(&mut app, r.center(), e), "{size}: the mouse reaches {name}");
        }
        let text = one::<WarningText>(&mut app);
        let r = rect(&app, text);
        assert!(r.min.x >= banner.min.x - 1.0 && r.max.x <= banner.max.x + 1.0, "{size}: the words stay in the question's width");
    }
}

/// Play it anyway: paid, trashed, and the log says nothing happens.
#[test]
fn play_it_anyway_plays_it_for_nothing() {
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("warn-anyway");
        let mut app = page(&dir.0, size, BUGGY, |s| s.hand(Seat::P0, &["OP08-053", FILLER46]).don(Seat::P0, 10, 0, 0));
        let (before, files_before) = (serial(&app), saved(&dir.0));
        press_play(&mut app, "OP08-053");
        let button = one::<PlayAnywayButton>(&mut app);
        click_on(&mut app, button);
        assert!(!warned(&mut app), "{size}: the warning is gone");
        assert!(serial(&app) > before, "{size}: it was played");
        let board = play(&app).session.board(false);
        assert_eq!(hand_of(&app, "OP08-053"), 0, "{size}: out of the hand");
        assert_eq!((board.me.don_active, board.me.don_rested), (9, 1), "{size}: its DON!! were rested");
        assert!(board.me.trash.iter().any(|b| b.name.starts_with("Thank You")), "{size}: it is in the trash");
        assert!(play(&app).session.log().iter().any(|l| l.text.contains("nothing happens")), "{size}: the log says so");
        assert_ne!(saved(&dir.0), files_before, "{size}: the move is saved");
    }
}

/// Don't play: the table, the decision and the saved files are as before the click.
#[test]
fn dont_play_changes_nothing() {
    let dir = TempDir::new("warn-dont");
    let mut app = page(&dir.0, SMALL, BUGGY, |s| s.hand(Seat::P0, &["OP08-053", FILLER46]).don(Seat::P0, 10, 0, 0));
    let (before, files_before, board, options) = (serial(&app), saved(&dir.0), play(&app).session.board(false), play(&app).session.options());
    press_play(&mut app, "OP08-053");
    let button = one::<DontPlayButton>(&mut app);
    click_on(&mut app, button);
    assert!(!warned(&mut app), "the warning is gone");
    assert_eq!(serial(&app), before);
    assert_eq!(saved(&dir.0), files_before, "no file was written or changed");
    assert_eq!(play(&app).session.board(false), board);
    assert_eq!(play(&app).session.options(), options, "the same options are offered");
    assert_eq!(hand_of(&app, "OP08-053"), 1);
}

/// An Event that works has no warning: under a Whitebeard Pirates Leader, OP08-053 plays at once, and so do
/// Events whose price is paid.
#[test]
fn an_event_that_works_has_no_warning() {
    let dir = TempDir::new("warn-works");
    for (id, leader, build) in [
        ("OP08-053", NEWGATE, (|s: optcg_core::testing::Scenario| s.hand(Seat::P0, &["OP08-053", FILLER46]).don(Seat::P0, 10, 0, 0)) as fn(_) -> _),
        ("EB01-051", BUGGY, |s| s.hand(Seat::P0, &["EB01-051", FILLER46]).don(Seat::P0, 10, 0, 0)),
        ("OP15-077", BUGGY, |s| s.hand(Seat::P0, &["OP15-077", FILLER46]).don(Seat::P0, 3, 0, 7)),
        ("OP01-055", BUGGY, |s| s.hand(Seat::P0, &["OP01-055"]).field(Seat::P0, &[FILLER46; 3]).don(Seat::P0, 10, 0, 0)),
    ] {
        let mut app = page(&dir.0, SMALL, leader, build);
        let before = serial(&app);
        press_play(&mut app, id);
        assert!(!warned(&mut app), "{id}: no warning");
        assert!(serial(&app) > before, "{id}: the click played it at once");
        assert_eq!(hand_of(&app, id), 0, "{id}");
    }
}

/// A price that can't be paid warns too: an Event with no DON!! on the field, with a deck of one, with no active DON!!.
#[test]
fn a_price_that_cant_be_paid_warns_too() {
    let dir = TempDir::new("warn-price");
    for (id, build, want) in [
        ("OP15-077", (|s: optcg_core::testing::Scenario| s.hand(Seat::P0, &["OP15-077", FILLER46]).don(Seat::P0, 0, 0, 10)) as fn(_) -> _, "You can't pay DON!! \u{2212}1, so Lightning Dragon would do nothing."),
        ("EB01-051", |s| s.hand(Seat::P0, &["EB01-051", FILLER46]).deck(Seat::P0, &[FILLER46]).don(Seat::P0, 10, 0, 0), "You can't trash 2 cards from the top of your deck, so Finger Pistol would do nothing."),
        ("EB05-040", |s| s.hand(Seat::P0, &["EB05-040", FILLER46]).don(Seat::P0, 0, 10, 0), "You can't return 1 of your active DON!! cards to your DON!! deck, so You Need Me, Don't You?!!\u{2661} would do nothing."),
        ("OP01-055", |s| s.hand(Seat::P0, &["OP01-055", FILLER46]).don(Seat::P0, 10, 0, 0), "You can't rest 2 of your Characters, so You Can Be My Samurai!! would do nothing."),
    ] {
        let mut app = page(&dir.0, SMALL, BUGGY, build);
        let before = serial(&app);
        press_play(&mut app, id);
        assert!(warned(&mut app), "{id}: the question warns");
        let words = question(&mut app);
        assert!(words.iter().any(|w| w.starts_with(want) && w.ends_with("You would still pay its cost and trash it. Play it anyway?")), "{id}: {words:?}");
        assert_eq!(serial(&app), before, "{id}: nothing was played");
    }
}

/// OP12-016, -017 and -019 warn once they load.
#[test]
#[ignore = "AttachActiveDon not built"]
fn the_rayleigh_events_warn() {
    let dir = TempDir::new("warn-rayleigh");
    for id in ["OP12-016", "OP12-017", "OP12-019"] {
        let mut app = page(&dir.0, SMALL, BUGGY, |s| s.hand(Seat::P0, &[id, FILLER46]).don(Seat::P0, 1, 0, 9));
        press_play(&mut app, id);
        assert!(warned(&mut app), "{id}");
    }
}

/// A [Counter] warns too: OP09-078 with no other card to trash, at the Counter Step of the AI's attack.
#[test]
fn a_counter_event_warns_at_the_counter_step() {
    let dir = TempDir::new("warn-counter");
    let mut app = page(&dir.0, SMALL, BUGGY, |s| {
        s.turn(4, Seat::P1).hand(Seat::P0, &["OP09-078"]).don(Seat::P0, 5, 0, 5).field(Seat::P1, &["OP01-023"])
    });
    let attacker = play(&app).session.board(false).opp.characters[0].uid.expect("its Character");
    let target = play(&app).session.board(false).me.leader.uid.expect("my Leader");
    // The AI's attack, played on the game itself.
    {
        let mut play = play_mut(&mut app);
        assert!(play.session.bot_plays(Action::Attack(attacker)));
        assert!(play.session.bot_plays(Action::Pick(target)));
    }
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    assert!(play(&app).session.options().iter().any(|o| o.action == Action::Pick(card_of(&app, "OP09-078"))), "the Counter is offered at the Counter Step");
    let before = serial(&app);
    press_play(&mut app, "OP09-078");
    assert!(warned(&mut app), "the Counter warns");
    let words = question(&mut app);
    assert!(words.iter().any(|w| w.starts_with("You can't pay DON!! \u{2212}2 and trash 1 card from your hand, so Gum-Gum Giant would do nothing.")), "{words:?}");
    assert_eq!(serial(&app), before);
}

/// Another decision, or another card, ends the warning: it never stands for a click that isn't there any more.
#[test]
fn the_warning_goes_with_the_card_or_the_decision() {
    let dir = TempDir::new("warn-goes");
    let mut app = page(&dir.0, SMALL, BUGGY, |s| s.hand(Seat::P0, &["OP08-053", FILLER46]).don(Seat::P0, 10, 0, 0).field(Seat::P0, &[FILLER46]));
    press_play(&mut app, "OP08-053");
    assert!(warned(&mut app));
    let other = play(&app).session.board(false).me.characters[0].uid.expect("a Character");
    send(&mut app, UiCommand::Select(other));
    updates(&mut app, 3);
    assert!(!warned(&mut app), "a click on another card drops it");
    press_play(&mut app, "OP08-053");
    assert!(warned(&mut app));
    let end = play(&app).session.options().iter().find(|o| o.action == Action::EndTurn).map(|o| o.index).expect("End turn");
    let now = serial(&app);
    send(&mut app, UiCommand::Choose { serial: now, index: end });
    updates(&mut app, 3);
    assert!(!warned(&mut app), "the next decision drops it");
    assert_eq!(hand_of(&app, "OP08-053"), 1, "the Event was never played");
}

/// A click that was made for a warning of an earlier decision does nothing.
#[test]
fn a_late_play_it_anyway_is_ignored() {
    let dir = TempDir::new("warn-late");
    let mut app = page(&dir.0, SMALL, BUGGY, |s| s.hand(Seat::P0, &["OP08-053", FILLER46]).don(Seat::P0, 10, 0, 0));
    press_play(&mut app, "OP08-053");
    let index = play(&app).session.options().iter().find(|o| matches!(o.action, Action::Activate { .. })).map(|o| o.index).expect("the Event's Play");
    let late = serial(&app);
    let end = play(&app).session.options().iter().find(|o| o.action == Action::EndTurn).map(|o| o.index).expect("End turn");
    send(&mut app, UiCommand::Choose { serial: late, index: end });
    updates(&mut app, 3);
    let after = serial(&app);
    send(&mut app, UiCommand::PlayAnyway { serial: late, index });
    updates(&mut app, 3);
    assert_eq!(serial(&app), after, "a Play it anyway of the old decision plays nothing");
    assert!(matches!(play(&app).session.waiting(), Waiting::Bot | Waiting::Me));
}

/// A replay never warns, and a click in it does nothing.
#[test]
fn a_replay_never_warns() {
    let dir = TempDir::new("warn-replay");
    let layout = layout_app_sized(&dir.0, SMALL);
    let mut app = replay_in(layout, |_| {});
    pickable(&mut app);
    send(&mut app, UiCommand::ReplayTo(20));
    updates(&mut app, 4);
    assert!(!warned(&mut app));
    let index = play(&app).session.options().len();
    assert_eq!(index, 0, "a replay offers no options");
    // A click that would play an option, and one that confirms a warning, change nothing in a replay.
    let at = serial(&app);
    send(&mut app, UiCommand::Choose { serial: at, index: 0 });
    send(&mut app, UiCommand::PlayAnyway { serial: at, index: 0 });
    updates(&mut app, 3);
    assert_eq!((serial(&app), play(&app).warned.is_none()), (at, true), "nothing played, nothing warned");
    let _ = (LARGE, all::<CardNode>(&mut app).len());
}

/// The warning is not a move: a game where I click through it and one where I play the same Event with no
/// warning in the way end up with the same moves for both seats, the AI's included, and the same log.
#[test]
fn the_ai_is_never_warned() {
    use optcg_core::testing::Scenario;
    use optcg_play::session::Session;
    let dir = TempDir::new("warn-ai");
    let live = set_db_live();
    let game = || {
        Scenario::new(live.clone(), [BUGGY, ROCKS])
            .turn(3, Seat::P0)
            .deck(Seat::P0, &[FILLER46; 8])
            .deck(Seat::P1, &[FILLER46; 8])
            .life(Seat::P0, &[FILLER46; 3])
            .life(Seat::P1, &[FILLER46; 3])
            .hand(Seat::P0, &["OP15-077", FILLER46])
            .hand(Seat::P1, &["OP15-077", "EB01-051", FILLER46, FILLER46])
            .field(Seat::P1, &[FILLER46; 2])
            .don(Seat::P0, 0, 0, 10)
            .don(Seat::P1, 0, 0, 10)
            .build()
    };
    // Without the warning: straight through the session.
    let mut plain = Session::around(game(), Seat::P0);
    let index = |s: &Session| s.options().iter().find(|o| matches!(o.action, Action::Activate { .. })).map(|o| o.index).expect("the Event");
    plain.choose(plain.serial(), index(&plain)).expect("plays");
    let end = plain.options().iter().find(|o| o.action == Action::EndTurn).map(|o| o.index).expect("End turn");
    plain.choose(plain.serial(), end).expect("ends");
    for _ in 0..400 {
        if plain.waiting() != Waiting::Bot || !plain.bot_move() {
            break;
        }
    }
    // Through the page: warned, "Don't play", warned again, "Play it anyway".
    let mut app = page(&dir.0, SMALL, BUGGY, |s| s.hand(Seat::P0, &["OP15-077", FILLER46]).don(Seat::P0, 0, 0, 10));
    play_mut(&mut app).session = Session::around(game(), Seat::P0);
    play_mut(&mut app).speed = optcg_app::BotSpeed::Step;
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    press_play(&mut app, "OP15-077");
    assert!(warned(&mut app));
    let dont = one::<DontPlayButton>(&mut app);
    click_on(&mut app, dont);
    press_play(&mut app, "OP15-077");
    let anyway = one::<PlayAnywayButton>(&mut app);
    click_on(&mut app, anyway);
    let end = play(&app).session.options().iter().find(|o| o.action == Action::EndTurn).map(|o| o.index).expect("End turn");
    let now = serial(&app);
    send(&mut app, UiCommand::Choose { serial: now, index: end });
    updates(&mut app, 2);
    for _ in 0..400 {
        if play(&app).session.waiting() != Waiting::Bot || !play_mut(&mut app).session.bot_move() {
            break;
        }
    }
    let (a, b) = (plain.playtest(), play(&app).session.playtest());
    assert_eq!(a.saved.choices, b.saved.choices, "the same moves, the AI's too");
    assert_eq!(plain.log().iter().map(|l| &l.text).collect::<Vec<_>>(), play(&app).session.log().iter().map(|l| &l.text).collect::<Vec<_>>(), "the same log");
    assert!(plain.serial() > 3, "the AI played its turn");
}

fn set_db_live() -> std::sync::Arc<optcg_cards::CardDb> {
    optcg_cards::testing::set_db("1.46b")
}
