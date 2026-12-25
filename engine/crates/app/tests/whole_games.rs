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

/// A click on `target` at a point the mouse reaches. False when the mouse reaches no point of it.
fn click_on(app: &mut App, target: Entity) -> bool {
    // A node the page has redrawn since it was found, or one not laid out yet, can't be clicked.
    if app.world().get::<ComputedNode>(target).is_none() || app.world().get::<bevy::ui::UiGlobalTransform>(target).is_none() {
        return false;
    }
    let r = rect(app, target);
    let (c, half) = (r.center(), r.half_size());
    let at = (-4..=4)
        .flat_map(|y| (-4..=4).map(move |x| Vec2::new(x as f32, y as f32) / 4.5))
        .map(|f| c + half * f)
        .find(|&at| reaches(app, at, target));
    match at {
        Some(at) => {
            click_at(app, at);
            updates(app, 3);
            true
        }
        None => false,
    }
}

/// What a click on the card `uid` goes to: its strip in my hand, else its box.
fn card_place(app: &mut App, uid: Uid) -> Option<Entity> {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    let nodes: Vec<Entity> = q.iter(app.world()).filter(|(_, n)| n.uid == Some(uid)).map(|(e, _)| e).collect();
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
