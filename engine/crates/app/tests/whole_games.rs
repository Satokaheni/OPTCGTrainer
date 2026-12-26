//! Whole games played by the mouse alone (the new-pages plan, task 9): at every decision of mine each option has its
//! place on the page, and one picked at random is played by clicking where the page shows it, a button in the
//! question, the panel, the window or beside End turn, a green card, a lit DON!!, or a card selected first. Nothing
//! may be stuck and no option out of reach, at both sizes, with the decks of `decks/` and with decks of random
//! cards of the live set (the cards the first waves freed among them). `WHOLE_GAMES` sets how many games of each
//! kind (default 6).

mod common;

use std::path::Path;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    BotSpeed, CardNode, ConfirmButton, DonTarget, Library, MyHand, OptionButton, SendPicks, UiCommand,
};
use optcg_cards::{CardIdx, CardKind, DeckFormat, DeckList, fits_leader, idle_under, problems};
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::{Action, Seat, Uid};
use optcg_play::decks::DeckFile;
use optcg_play::options::OptionView;
use optcg_play::session::{First, GameSetup, Waiting};

const SMALL: UVec2 = UVec2::new(1280, 800);
const LARGE: UVec2 = UVec2::new(1600, 1000);

fn games() -> u64 {
    std::env::var("WHOLE_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(6)
}

fn all<C: Component>(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    q.iter(app.world()).collect()
}

/// A click on `target` at a point the mouse reaches, once the wheel has brought it into view when a
/// scroll area holds it out of sight, as a person scrolls to it. False when the mouse reaches no
/// point of it.
fn click_on(app: &mut App, target: Entity) -> bool {
    // A node the page has redrawn since it was found, or one not laid out yet, can't be clicked.
    if app.world().get::<ComputedNode>(target).is_none() || app.world().get::<bevy::ui::UiGlobalTransform>(target).is_none() {
        return false;
    }
    for _ in 0..4 {
        let r = rect(app, target);
        let (c, half) = (r.center(), r.half_size());
        let at = (-4..=4)
            .flat_map(|y| (-4..=4).map(move |x| Vec2::new(x as f32, y as f32) / 4.5))
            .map(|f| c + half * f)
            .find(|&at| reaches(app, at, target));
        if let Some(at) = at {
            click_at(app, at);
            updates(app, 3);
            return true;
        }
        if !wheel_toward(app, target) {
            break;
        }
    }
    false
}

/// Whether a person sees a scrollbar beside `area`: it is laid out (not `Display::None`), has a width
/// and is not hidden.
fn bar_shows(app: &mut App, area: Entity) -> bool {
    let mut q = app.world_mut().query::<(&bevy::ui_widgets::Scrollbar, &Node, &InheritedVisibility, &ComputedNode)>();
    q.iter(app.world()).any(|(bar, node, seen, computed)| bar.target == area && node.display != Display::None && seen.get() && computed.size().x > 0.0)
}

/// Turns the wheel over the scroll area that holds `target`, toward it, when a scrollbar beside the
/// area shows a person that it scrolls. False when no such area holds it or the wheel moved
/// nothing.
fn wheel_toward(app: &mut App, target: Entity) -> bool {
    use bevy::input::mouse::MouseScrollUnit;
    use bevy::input::touch::TouchPhase;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerScroll};
    use bevy::picking::pointer::{Location, PointerId};
    let mut area = target;
    loop {
        let Some(parent) = app.world().get::<ChildOf>(area) else { return false };
        area = parent.parent();
        if app.world().get::<bevy::ui_widgets::ScrollArea>(area).is_some() {
            break;
        }
    }
    if !bar_shows(app, area) {
        return false;
    }
    let down = rect(app, target).center().y - rect(app, area).center().y;
    let before = app.world().get::<ScrollPosition>(area).map(|s| s.0);
    let location = Location { target: bevy::camera::NormalizedRenderTarget::None { width: 1280, height: 800 }, position: rect(app, area).center() };
    app.world_mut().trigger(PointerScroll {
        entity: area,
        pointer: Pointer::new(PointerId::Mouse, location),
        unit: MouseScrollUnit::Pixel,
        x: 0.0,
        y: -down,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        phase: TouchPhase::Moved,
    });
    updates(app, 2);
    app.world().get::<ScrollPosition>(area).map(|s| s.0) != before
}

/// What a click on the card `uid` goes to: its copy in the window's list (the window also shows
/// the effect's own card beside its title, where a click only reads it), else its strip in my hand,
/// else its box.
fn card_place(app: &mut App, uid: Uid) -> Option<Entity> {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    let mut nodes: Vec<Entity> = q.iter(app.world()).filter(|(_, n)| n.uid == Some(uid)).map(|(e, _)| e).collect();
    let lists = all::<optcg_app::PopUpCards>(app);
    nodes.sort_by_key(|&e| !lists.iter().any(|&l| under(app, e, l)));
    let hand = all::<MyHand>(app).first().copied();
    nodes.into_iter().find_map(|e| {
        if hand.is_some_and(|h| under(app, e, h)) {
            app.world().get::<ChildOf>(e).map(|p| p.parent())
        } else {
            Some(e)
        }
    })
}

fn buttons_of(app: &mut App, o: &OptionView) -> Vec<Entity> {
    let serial = serial(app);
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    q.iter(app.world()).filter(|(_, b)| b.index == o.index && b.serial == serial).map(|(e, _)| e).collect()
}

fn press_button(app: &mut App, o: &OptionView) -> bool {
    let before = serial(app);
    let pressed = buttons_of(app, o).into_iter().any(|b| click_on(app, b));
    if pressed && play(app).warning().is_some() {
        warned_first(app, o, before);
    }
    pressed
}

/// The press raised the warning before an Event that would do nothing: nothing was played, both of its buttons are
/// in reach, **Don't play** closes it and changes nothing, and the second press plays it with **Play it anyway**.
fn warned_first(app: &mut App, o: &OptionView, before: u64) {
    WARNINGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(serial(app), before, "{}: the warning played nothing", o.label);
    let (anyway, dont) = (all::<optcg_app::PlayAnywayButton>(app), all::<optcg_app::DontPlayButton>(app));
    assert!(anyway.len() == 1 && dont.len() == 1, "{}: both buttons of the warning are there", o.label);
    assert!(click_on(app, dont[0]), "{}: the mouse reaches Don't play", o.label);
    assert!(play(app).warning().is_none() && serial(app) == before, "{}: Don't play changes nothing", o.label);
    // The click on Don't play also emptied the panel, as a click elsewhere does: the card is clicked again.
    if buttons_of(app, o).is_empty()
        && let Some(place) = o.card.and_then(|uid| card_place(app, uid))
    {
        click_on(app, place);
    }
    let again = buttons_of(app, o).into_iter().any(|b| click_on(app, b));
    assert!(again && play(app).warning().is_some(), "{}: the second press warns again", o.label);
    let anyway = all::<optcg_app::PlayAnywayButton>(app);
    assert!(anyway.len() == 1 && click_on(app, anyway[0]), "{}: the mouse reaches Play it anyway", o.label);
}

static MISSENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static CHECKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many warnings the games met.
static WARNINGS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Plays option `o` of the decision by clicking where the page shows it.
fn play_by_click(app: &mut App, o: &OptionView) -> Result<(), String> {
    let before = serial(app);
    let moved = |app: &App| serial(app) > before;
    if press_button(app, o) && moved(app) {
        return Ok(());
    }
    let board = play(app).session.board(false);
    match o.action {
        Action::PickDon(spot) => {
            let mut q = app.world_mut().query::<(Entity, &DonTarget)>();
            let lit: Vec<Entity> = q.iter(app.world()).filter(|(_, t)| t.0 == spot).map(|(e, _)| e).collect();
            if lit.into_iter().any(|e| click_on(app, e)) && moved(app) {
                return Ok(());
            }
            Err(format!("no lit DON!! of {spot:?} the mouse reaches"))
        }
        Action::Attack(uid) => {
            let place = card_place(app, uid).ok_or("the attacker isn't drawn")?;
            if !click_on(app, place) {
                return Err(format!("{}: the mouse reaches no point of the attacker", o.label));
            }
            let targets = play(app).session.attack_targets(uid);
            for t in targets {
                if let Some(place) = card_place(app, t)
                    && click_on(app, place)
                    && moved(app)
                {
                    return Ok(());
                }
            }
            Err(format!("{}: no green target the mouse reaches", o.label))
        }
        Action::Pick(_) | Action::Button { kind: optcg_core::ButtonKind::FinalizeTopDeck, .. } if board.arrange.is_some() => {
            // A put-back: the cards are dragged into their order and one button puts them all, as these options in turn.
            if let Some(put) = all::<optcg_app::PutBackButton>(app).first().copied()
                && click_on(app, put)
                && moved(app)
            {
                return Ok(());
            }
            Err(format!("{}: the put-back's button isn't reached", o.label))
        }
        Action::Pick(uid) if uid < ORDER_BASE => {
            let place = card_place(app, uid).ok_or_else(|| format!("{}: the card isn't drawn", o.label))?;
            if !click_on(app, place) {
                return Err(format!("{}: the mouse reaches no point of the card", o.label));
            }
            if moved(app) {
                return Ok(());
            }
            // Selected: its button, the window's Confirm, or the step's send button.
            if press_button(app, o) && moved(app) {
                return Ok(());
            }
            if let Some(many) = board.many.as_ref() {
                let mut chosen = vec![uid];
                for &c in many.cards.iter().filter(|&&c| c != uid) {
                    if chosen.len() >= many.most {
                        break;
                    }
                    if let Some(place) = card_place(app, c) {
                        let _ = click_on(app, place);
                        chosen = play(app).picked();
                    }
                }
                if let Some(send) = all::<SendPicks>(app).first().copied()
                    && click_on(app, send)
                    && moved(app)
                {
                    return Ok(());
                }
            }
            if let Some(confirm) = all::<ConfirmButton>(app).first().copied()
                && click_on(app, confirm)
                && moved(app)
            {
                return Ok(());
            }
            Err(format!("{}: selected, but nothing sends it", o.label))
        }
        _ => match o.card {
            Some(uid) => {
                let place = card_place(app, uid).ok_or_else(|| format!("{}: the card isn't drawn", o.label))?;
                if !click_on(app, place) {
                    return Err(format!("{}: the mouse reaches no point of the card", o.label));
                }
                if press_button(app, o) && moved(app) {
                    return Ok(());
                }
                // Giving a DON!! is the picker's "Give N DON!!".
                let mut q = app.world_mut().query::<(Entity, &optcg_app::DonGive)>();
                let gives: Vec<Entity> = q.iter(app.world()).filter(|(_, g)| g.index == o.index).map(|(e, _)| e).collect();
                if gives.into_iter().any(|g| click_on(app, g)) && moved(app) {
                    return Ok(());
                }
                Err(format!("{}: the card is selected but has no button the mouse reaches", o.label))
            }
            None => {
                // The window's own buttons: None, and the [Trigger]'s two.
                let nones = all::<optcg_app::NoneButton>(app);
                let own = [nones.clone(), all::<optcg_app::UseTrigger>(app), all::<optcg_app::DontUseTrigger>(app)].concat();
                for b in own {
                    if nones.contains(&b) {
                        let was = serial(app);
                        if click_on(app, b) && serial(app) > was {
                            return Ok(());
                        }
                        continue;
                    }
                    let was = serial(app);
                    let words = {
                        let mut q = app.world_mut().query::<(Entity, &Text)>();
                        q.iter(app.world()).filter(|(e, _)| under(app, *e, b)).map(|(_, t)| t.0.clone()).collect::<Vec<_>>()
                    };
                    if words.iter().any(|w| o.label.contains(w.as_str()) || w.contains(o.label.as_str())) && click_on(app, b) && serial(app) > was {
                        return Ok(());
                    }
                }
                let mut dump = Vec::new();
                for kind in 0..2 {
                    let found = if kind == 0 { all::<optcg_app::NoneButton>(app) } else { all::<OptionButton>(app) };
                    for b in found {
                        let words = {
                            let mut q = app.world_mut().query::<(Entity, &Text)>();
                            q.iter(app.world()).filter(|(e, _)| under(app, *e, b)).map(|(_, t)| t.0.clone()).collect::<Vec<_>>()
                        };
                        let r = rect(app, b);
                        let reached = reaches(app, r.center(), b);
                        dump.push(format!("{} {words:?} {r:?} reached {reached}", if kind == 0 { "none" } else { "option" }));
                    }
                }
                Err(format!("{} ({:?}) has no button the mouse reaches: {dump:?}", o.label, o.action))
            }
        },
    }
}

/// One game: my moves are random options played by the mouse, the AI's go on by themselves.
fn game(app: &mut App, seed: u64, label: &str) -> Result<usize, String> {
    let mut rng = Rng::new(seed ^ 0x51);
    let mut moves = 0;
    let mut idle = 0;
    for _ in 0..40_000 {
        match play(app).session.waiting() {
            Waiting::Over(_) => return Ok(moves),
            Waiting::Bot => {
                send(app, UiCommand::NextBotMove);
                updates(app, 2);
                continue;
            }
            Waiting::Me => {}
        }
        let options = play(app).session.options();
        if options.is_empty() {
            idle += 1;
            if idle > 20 {
                return Err(format!("{label}: I decide with no option"));
            }
            updates(app, 2);
            continue;
        }
        // A decision the page answers by itself (R73, R28, R37) is the page's, not the mouse's: wait for it.
        if play(app).session.at_once().is_some() && !play(app).session.board(false).popup.is_some_and(|p| !p.cards.is_empty()) {
            idle += 1;
            if idle > 20 {
                return Err(format!("{label}: the page never answered its at-once decision"));
            }
            updates(app, 2);
            continue;
        }
        let o = options[rng.below(options.len() as u32) as usize].clone();
        let before = serial(app);
        let single = {
            let b = play(app).session.board(false);
            b.arrange.is_none() && b.many.is_none()
        };
        if let Err(why) = play_by_click(app, &o) {
            return Err(format!("{label}, move {before}: {why} (options: {:?})", options.iter().map(|o| &o.label).collect::<Vec<_>>()));
        }
        // The move recorded at that serial is the option clicked (put-backs and steps that pick several send more).
        if single {
            let played = play(app).session.playtest().saved.choices.get(before as usize).copied();
            CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if played != Some(o.index as u32) {
                MISSENT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                return Err(format!("{label}, move {before}: clicked {} (index {}), the game played {played:?}", o.label, o.index));
            }
        }
        send(app, UiCommand::Deselect);
        moves += 1;
        if moves > 1_500 {
            return Ok(moves);
        }
    }
    Err(format!("{label}: the game never ended"))
}

fn live_app(dir: &Path, size: UVec2) -> App {
    let mut app = layout_app_sized(dir, size);
    pickable(&mut app);
    // The wheel scrolls a scroll area, as the program's own plugins have it.
    app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    let live = app.world().resource::<Library>().sets.named("1.46b").expect("the live set loads");
    app.world_mut().resource_mut::<Library>().db = live;
    app
}

fn start(app: &mut App, mine: DeckFile, bots: DeckFile, seed: u64) {
    let setup = GameSetup { mine, bots, me: Seat::P0, first: if seed.is_multiple_of(2) { First::Me } else { First::Bot }, seed };
    send(app, UiCommand::Start(setup));
    updates(app, 3);
    assert!(app.world().get_resource::<optcg_app::Play>().is_some(), "the game starts: {:?}", app.world().resource::<optcg_app::StartNotice>().0);
    play_mut(app).speed = BotSpeed::Step;
}

fn file_deck(name: &str) -> DeckFile {
    let text = std::fs::read_to_string(optcg_cards::repo_path(&format!("decks/{name}.txt"))).expect("a deck of decks/");
    DeckFile { name: name.to_owned(), text }
}

fn random_deck(app: &App, r: &mut Rng) -> DeckFile {
    let db = app.world().resource::<Library>().db.clone();
    let tested: Vec<String> = std::fs::read_to_string(optcg_cards::repo_path("engine/cards/tested-1.46b.txt"))
        .expect("the tested list")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let ok = |i: CardIdx| {
        let d = db.def(i);
        d.unsupported.is_empty() && !d.actions.is_empty() && tested.contains(&d.id)
    };
    let leaders: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| ok(i) && db.def(i).kind == CardKind::Leader).collect();
    for _ in 0..200 {
        let leader = leaders[r.below(leaders.len() as u32) as usize];
        let mut pool: Vec<CardIdx> = (0..db.len() as u16)
            .map(CardIdx)
            .filter(|&i| ok(i) && db.def(i).kind != CardKind::Leader && fits_leader(db.def(leader), db.def(i), DeckFormat::Unlimited, &db) && !idle_under(db.def(leader), db.def(i)))
            .collect();
        r.shuffle(&mut pool);
        let mut list = DeckList { leader: Some(db.def(leader).id.clone()), format: DeckFormat::Unlimited, ..DeckList::default() };
        let mut left = 50u8;
        for &i in &pool {
            let n = left.min(4);
            if n == 0 {
                break;
            }
            list.cards.push((db.def(i).id.clone(), n));
            left -= n;
        }
        if left == 0 && problems(&list, &db).is_empty() {
            let mut text = format!("1x{}\n", db.def(leader).id);
            for (id, n) in &list.cards {
                text.push_str(&format!("{n}x{id}\n"));
            }
            return DeckFile { name: format!("random-{}", db.def(leader).id), text };
        }
    }
    panic!("no deck of random cards was made");
}

fn run(kind: &str, make: impl Fn(&App, u64) -> [DeckFile; 2]) {
    let mut played = 0usize;
    let mut moves = 0usize;
    let mut failures = Vec::new();
    for size in [SMALL, LARGE] {
        for seed in 1..=games() {
            let dir = TempDir::new("whole");
            let mut app = live_app(&dir.0, size);
            let [mine, bots] = make(&app, seed);
            start(&mut app, mine, bots, seed);
            match game(&mut app, seed, &format!("{kind} {size} seed {seed}")) {
                Ok(m) => {
                    played += 1;
                    moves += m;
                }
                Err(e) => failures.push(e),
            }
        }
    }
    println!("{kind}: {played} games, {moves} moves of mine played by the mouse, {} warnings before an Event for nothing met, {} clicks checked against the move played, {} played another option, {} failures", WARNINGS.load(std::sync::atomic::Ordering::Relaxed), CHECKED.load(std::sync::atomic::Ordering::Relaxed), MISSENT.load(std::sync::atomic::Ordering::Relaxed), failures.len());
    assert!(failures.is_empty(), "{} of {} games stopped, the first:\n{}", failures.len(), failures.len() + played, failures[0]);
    assert!(moves > 200, "{moves} moves");
}

/// The training decks of `decks/`, each side in turn.
#[test]
fn whole_games_with_the_decks_of_the_decks_folder_by_the_mouse() {
    run("decks/", |_, seed| {
        // The decks of the folder that start in the live set: the two training decks, each side in turn.
        let names = ["rocks", "buggy_user"];
        [file_deck(names[(seed % 2) as usize]), file_deck(names[((seed + 1) % 2) as usize])]
    });
}

/// Decks of random cards of the live set: every kind of question the cards ask comes up.
#[test]
fn whole_games_with_random_cards_by_the_mouse() {
    run("random cards", |app, seed| {
        let mut r = Rng::new(seed * 7919 + 3);
        [random_deck(app, &mut r), random_deck(app, &mut r)]
    });
}

const JINBE: &str = "OP11-021";
const CHOPPER: &str = "OP09-029";

/// Jinbe (OP11-021) leads me with three rested Tony Tony.Chopper (OP09-029): when my turn ends,
/// their four [End of Your Turn] effects wait, and the question asks which resolves first, with a
/// button for each (random cards, seed 65, move 209).
fn four_effects_to_order(app: &mut App) {
    put_in_position_of(app, [JINBE, LEADERS[1]], |s| s.rested_field(Seat::P0, &[CHOPPER; 3]).don(Seat::P0, 0, 3, 7));
    let end = play(app).session.options().into_iter().find(|o| o.action == Action::EndTurn).expect("End turn");
    let now = serial(app);
    send(app, UiCommand::Choose { serial: now, index: end.index });
    updates(app, 3);
    let labels: Vec<String> = play(app).session.options().into_iter().map(|o| o.label).collect();
    assert!(labels.len() == 4 && labels.iter().all(|l| l.starts_with("Resolve ")), "four effects to order: {labels:?}");
}

/// Four buttons are more than the question holds at either size. A scrollbar beside them shows
/// that they scroll, and the mouse plays the last one once the wheel brings it into view.
#[test]
fn the_questions_buttons_scroll_beside_a_scrollbar_to_the_last() {
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("whole-order");
        let mut app = live_app(&dir.0, size);
        start(&mut app, file_deck("rocks"), file_deck("buggy_user"), 2);
        four_effects_to_order(&mut app);
        let last = play(&app).session.options().pop().expect("an option");
        let button = buttons_of(&mut app, &last)[0];
        let centre = rect(&app, button).center();
        assert!(!reaches(&mut app, centre, button), "{size}: the last button is out of sight before the wheel");
        let row = one::<optcg_app::PromptButtons>(&mut app);
        assert!(bar_shows(&mut app, row), "{size}: a scrollbar shows beside the question's buttons");
        let narrowed = beside_width(&app, row);
        assert!(narrowed.0 < narrowed.1 - 1.0, "{size}: the shown bar takes room from the buttons: {narrowed:?}");
        for _ in 0..6 {
            updates(&mut app, 1);
            assert!(bar_shows(&mut app, row), "{size}: the bar stays shown while the buttons overflow");
            assert_eq!(beside_width(&app, row), narrowed, "{size}: the layout holds still");
        }
        let before = serial(&app);
        assert_eq!(play_by_click(&mut app, &last), Ok(()), "{size}: the mouse plays the last button");
        assert_eq!(play(&app).session.playtest().saved.choices.get(before as usize).copied(), Some(last.index as u32), "{size}: the last button's option was played");
    }
}

/// The width of the question's buttons and of the row they share with their scrollbar.
fn beside_width(app: &App, buttons: Entity) -> (f32, f32) {
    let width = |e: Entity| app.world().get::<ComputedNode>(e).expect("laid out").size().x;
    let beside = app.world().get::<ChildOf>(buttons).expect("the row of buttons and bar").parent();
    (width(buttons), width(beside))
}

/// A question whose buttons and words fit has nothing to scroll: no scrollbar shows beside either, however the
/// frames go on. Seed 2's first question.
#[test]
fn a_question_whose_buttons_fit_shows_no_scrollbar_beside_them() {
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("whole-fit");
        let mut app = live_app(&dir.0, size);
        start(&mut app, file_deck("rocks"), file_deck("buggy_user"), 2);
        let row = one::<optcg_app::PromptButtons>(&mut app);
        let words = one::<optcg_app::BannerScroll>(&mut app);
        let own = app.world().get::<ComputedNode>(row).expect("laid out");
        assert!(own.content_size().y <= own.size().y + 1.0, "{size}: nothing to scroll in the buttons");
        for _ in 0..4 {
            assert!(!bar_shows(&mut app, row), "{size}: no scrollbar beside buttons that fit");
            assert!(!bar_shows(&mut app, words), "{size}: no scrollbar beside words that fit");
            updates(&mut app, 1);
        }
    }
}

/// With nothing to scroll, the question's buttons get the whole row: the idle scrollbar and its gap (10 pt) give
/// their room back. Seed 2's first question, where the buttons measured 276 of 286 pt.
#[test]
fn the_questions_buttons_get_the_whole_row_when_nothing_scrolls() {
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("whole-room");
        let mut app = live_app(&dir.0, size);
        start(&mut app, file_deck("rocks"), file_deck("buggy_user"), 2);
        let row = one::<optcg_app::PromptButtons>(&mut app);
        for _ in 0..4 {
            let (buttons, whole) = beside_width(&app, row);
            assert!((buttons - whole).abs() < 0.5, "{size}: the buttons get the whole row: {buttons} of {whole}");
            updates(&mut app, 1);
        }
    }
}

/// The AI's Leader attacks mine and I use Imperial Flame (OP08-094) from my hand as a [Counter]: it
/// is in my trash by then, so "place 3 cards from your trash at the bottom of your deck" offers
/// Imperial Flame itself, and the window shows it twice, beside its title and in its list (random
/// cards, seed 86, move 110). Returns its uid.
fn imperial_flame_offers_itself(app: &mut App) -> Uid {
    use optcg_core::ZoneKind;
    use optcg_core::actions::ButtonKind;
    use optcg_core::testing::{Scenario, uid};
    const FLAME: &str = "OP08-094";
    let db = app.world().resource::<Library>().db.clone();
    let mut g = Scenario::new(db, LEADERS)
        .turn(3, Seat::P1)
        .field(Seat::P1, &[FILLER])
        .hand(Seat::P0, &[FLAME])
        .don(Seat::P0, 3, 0, 7)
        .life(Seat::P0, &[FILLER, FILLER])
        .trash(Seat::P0, &[FILLER; 4])
        .deck(Seat::P0, &[FILLER; 8])
        .deck(Seat::P1, &[FILLER; 8])
        .build();
    let flame = uid(&g, Seat::P0, ZoneKind::Hand, FLAME);
    let attacker = g.zone(Seat::P1, ZoneKind::Leader)[0].0;
    let leader = g.zone(Seat::P0, ZoneKind::Leader)[0].0;
    let button = |kind| Action::Button { kind, choice: -1 };
    for action in [Action::Attack(attacker), Action::Pick(leader), button(ButtonKind::NoBlocker)] {
        g.apply(&action).unwrap_or_else(|e| panic!("{action:?} was refused: {e}"));
    }
    play_mut(app).session = optcg_play::session::Session::around(g, Seat::P0);
    play_mut(app).dirty = true;
    updates(app, 3);
    for _ in 0..8 {
        let offered = play(app).session.board(false).popup.and_then(|p| p.take).is_some_and(|t| t.offered.contains(&flame));
        if offered {
            return flame;
        }
        let options = play(app).session.options();
        // Imperial Flame is used, and each step that follows is answered yes.
        let go = options
            .iter()
            .find(|o| o.card == Some(flame))
            .or_else(|| options.iter().find(|o| !o.label.starts_with("Don't") && !matches!(o.action, Action::Button { kind: ButtonKind::Cancel, .. })))
            .unwrap_or_else(|| panic!("an option on the way: {options:?}"));
        let now = serial(app);
        send(app, UiCommand::Choose { serial: now, index: go.index });
        updates(app, 3);
    }
    panic!("the window never offered Imperial Flame: {:?}", play(app).session.options());
}

/// A person picks the card in the window's list, where it has its green outline, and the mouse
/// does too: the copy beside the window's title only reads the card.
#[test]
fn a_card_its_own_window_offers_is_picked_in_the_windows_list() {
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("whole-own-card");
        let mut app = live_app(&dir.0, size);
        start(&mut app, file_deck("rocks"), file_deck("buggy_user"), 2);
        let flame = imperial_flame_offers_itself(&mut app);
        let o = play(&app).session.options().into_iter().find(|o| o.action == Action::Pick(flame)).expect("an option picks Imperial Flame");
        assert_eq!(play_by_click(&mut app, &o), Ok(()), "{size}: the mouse picks Imperial Flame");
        // The three cards are then put in their order by the put-back's one button.
        if play(&app).session.board(false).arrange.is_some() {
            let put = play(&app).session.options()[0].clone();
            assert_eq!(play_by_click(&mut app, &put), Ok(()), "{size}: the three cards are put back");
        }
        let deck = play(&app).session.game().zone(Seat::P0, optcg_core::ZoneKind::Deck);
        assert!(deck.iter().any(|&(u, _)| u == flame), "{size}: Imperial Flame went to the bottom of my deck");
    }
}

const KOALA: &str = "ST35-004";
const BELO_BETTY: &str = "OP12-090";
/// A {Revolutionary Army} Character of 2000 power: it fits Koala's "4000 power or less".
const GINNY: &str = "EB04-045";

/// I play Koala (ST35-004) with Belo Betty (OP12-090) in my hand and `trash` in my trash, and answer each step
/// until "play up to 1 {Revolutionary Army} type Character card with 4000 power or less from your hand or
/// trash" is asked: its window shows my trash, and Belo Betty is offered from my hand, where the table shows
/// her (random cards, seed 92, move 44). Returns her uid.
fn koala_offers_belo_betty(app: &mut App, trash: &[&str]) -> Uid {
    use optcg_core::ZoneKind;
    use optcg_core::testing::{Scenario, uid};
    let db = app.world().resource::<Library>().db.clone();
    let g = Scenario::new(db, LEADERS)
        .turn(3, Seat::P0)
        .hand(Seat::P0, &[KOALA, BELO_BETTY])
        .don(Seat::P0, 10, 0, 0)
        .life(Seat::P0, &[FILLER, FILLER])
        .life(Seat::P1, &[FILLER, FILLER])
        .trash(Seat::P0, trash)
        .deck(Seat::P0, &[FILLER; 8])
        .deck(Seat::P1, &[FILLER; 8])
        .build();
    let koala = uid(&g, Seat::P0, ZoneKind::Hand, KOALA);
    let betty = uid(&g, Seat::P0, ZoneKind::Hand, BELO_BETTY);
    play_mut(app).session = optcg_play::session::Session::around(g, Seat::P0);
    play_mut(app).dirty = true;
    updates(app, 3);
    for _ in 0..10 {
        let offered = play(app).session.board(false).popup.and_then(|p| p.take).is_some_and(|t| t.offered.contains(&betty));
        if offered {
            return betty;
        }
        let options = play(app).session.options();
        let go = options
            .iter()
            .find(|o| o.card == Some(koala))
            .or_else(|| options.iter().find(|o| !o.label.starts_with("Don't") && !o.label.starts_with("End")))
            .unwrap_or_else(|| panic!("an option on the way: {options:?}"));
        let now = serial(app);
        send(app, UiCommand::Choose { serial: now, index: go.index });
        updates(app, 3);
    }
    panic!("Koala never offered Belo Betty: {:?}", play(app).session.options());
}

/// Koala's window shows only my trash, with no card that fits, and Belo Betty is green in my hand: the mouse plays her.
#[test]
fn a_card_of_my_hand_the_trash_window_offers_is_played_by_the_mouse() {
    for size in [SMALL, LARGE] {
        let dir = TempDir::new("whole-hand-or-trash");
        let mut app = live_app(&dir.0, size);
        start(&mut app, file_deck("rocks"), file_deck("buggy_user"), 2);
        let betty = koala_offers_belo_betty(&mut app, &[FILLER; 4]);
        let o = play(&app).session.options().into_iter().find(|o| o.action == Action::Pick(betty)).expect("an option picks Belo Betty");
        assert_eq!(play_by_click(&mut app, &o), Ok(()), "{size}: the mouse plays Belo Betty from my hand");
        let board = play(&app).session.game().zone(Seat::P0, optcg_core::ZoneKind::Characters);
        assert!(board.iter().any(|&(u, _)| u == betty), "{size}: Belo Betty is on my mat");
    }
}

/// The same, with a card in the trash that fits: the mouse plays Belo Betty from my hand, and in a second game from
/// the same position plays the trash card from the window.
#[test]
fn a_fitting_trash_card_and_a_hand_card_are_both_played_by_the_mouse() {
    use optcg_core::ZoneKind;
    for size in [SMALL, LARGE] {
        for from_hand in [true, false] {
            let dir = TempDir::new("whole-hand-and-trash");
            let mut app = live_app(&dir.0, size);
            start(&mut app, file_deck("rocks"), file_deck("buggy_user"), 2);
            let betty = koala_offers_belo_betty(&mut app, &[FILLER, GINNY, FILLER]);
            let ginny = play(&app).session.game().zone(Seat::P0, ZoneKind::Trash).into_iter().map(|(u, _)| u).find(|&u| play(&app).session.board(false).popup.and_then(|p| p.take).is_some_and(|t| t.offered.contains(&u))).expect("Ginny is offered from the trash");
            let want = if from_hand { betty } else { ginny };
            let o = play(&app).session.options().into_iter().find(|o| o.action == Action::Pick(want)).expect("an option picks it");
            assert_eq!(play_by_click(&mut app, &o), Ok(()), "{size}: the mouse plays {}", o.label);
            let mat = play(&app).session.game().zone(Seat::P0, ZoneKind::Characters);
            assert!(mat.iter().any(|&(u, _)| u == want), "{size}: {} is on my mat", o.label);
        }
    }
}
