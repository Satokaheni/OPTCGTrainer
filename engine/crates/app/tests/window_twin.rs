//! The screen's twin test: two like cards of one hand, deck or Life cards of the AI can't be told apart by me, so the
//! page must read the same after each of its moves whichever of the two it used: every word, every card picture and
//! every button, the window and the question included. The play crate's twin test does the same for the board
//! (`twin_board`); this one goes through the nodes the page draws. `WINDOW_TWINS` sets how many twins (default 80).

mod common;

use std::sync::Arc;

use bevy::prelude::*;
use common::*;
use optcg_app::{Library, PopUpWindow};
use optcg_cards::{CardDb, CardIdx, CardKind, Deck};
use optcg_core::bot::RandomBot;
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::setup::new_game_unchecked;
use optcg_core::{Action, DonSpot, Game, Seat, Uid, ZoneKind};
use optcg_play::session::Session;

const ME: Seat = Seat::P0;

fn zone_of(g: &Game, u: Uid) -> Option<ZoneKind> {
    ZoneKind::ALL.into_iter().find(|&z| g.zone(g.card(u).owner, z).iter().any(|&(x, _)| x == u))
}

fn swap(a: Action, u: Uid, v: Uid) -> Action {
    let sw = |x: Uid| if x == u { v } else if x == v { u } else { x };
    match a {
        Action::Deploy(x) => Action::Deploy(sw(x)),
        Action::Activate { card, choice } => Action::Activate { card: sw(card), choice },
        Action::Attack(x) => Action::Attack(sw(x)),
        Action::AttachDon(x) => Action::AttachDon(sw(x)),
        Action::Pick(x) if x < ORDER_BASE => Action::Pick(sw(x)),
        Action::PickDon(DonSpot::Given(x)) => Action::PickDon(DonSpot::Given(sw(x))),
        other => other,
    }
}

/// The card an action uses from a hand, a deck or the Life cards, if any.
fn used(g: &Game, a: &Action) -> Option<Uid> {
    let u = match *a {
        Action::Deploy(u) | Action::Pick(u) | Action::Activate { card: u, .. } if u < ORDER_BASE => u,
        _ => return None,
    };
    matches!(zone_of(g, u)?, ZoneKind::Hand | ZoneKind::Deck | ZoneKind::Life).then_some(u)
}

fn like(g: &Game, u: Uid) -> Vec<Uid> {
    let (owner, card, zone) = (g.card(u).owner, g.card(u).card, zone_of(g, u));
    let source = g.effect().map(|e| e.card).filter(|&s| zone_of(g, s) != Some(ZoneKind::Hand));
    if source == Some(u) {
        return Vec::new();
    }
    g.zone(owner, zone.expect("an area")).into_iter().filter(|&(x, c)| x != u && c == card && Some(x) != source).map(|(x, _)| x).collect()
}

fn decks(db: &Arc<CardDb>, list: &[String], r: &mut Rng) -> [Deck; 2] {
    let ok = |i: CardIdx| {
        let d = db.def(i);
        d.unsupported.is_empty() && !d.actions.is_empty() && list.contains(&d.id)
    };
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| ok(i)).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let cards: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader).collect();
    let plain: Vec<CardIdx> = (0..db.len() as u16)
        .map(CardIdx)
        .filter(|&i| {
            let d = db.def(i);
            d.kind == CardKind::Character && d.unsupported.is_empty() && d.actions.is_empty()
        })
        .collect();
    let mut one = || {
        let leader = leaders[r.below(leaders.len() as u32) as usize];
        let fits = |c: &CardIdx| optcg_cards::fits_leader(db.def(leader), db.def(*c), optcg_cards::DeckFormat::Unlimited, db);
        let mut pool: Vec<CardIdx> = cards.iter().copied().filter(fits).collect();
        r.shuffle(&mut pool);
        if pool.len() < 13 {
            let mut more: Vec<CardIdx> = plain.iter().copied().filter(fits).collect();
            r.shuffle(&mut more);
            pool.extend(more);
        }
        let mut v: Vec<CardIdx> = (0..50).map(|i| pool[i / 4]).collect();
        v.sort();
        Deck { name: "twin".into(), leader, cards: v }
    };
    [one(), one()]
}

/// The page on the live card set, with a game started. A page is made anew every hundred comparisons: replacing the
/// game under one page again and again grows it (the page keeps what it drew for each game it showed).
fn fresh_page(dir: &std::path::Path) -> App {
    let mut app = layout_app(dir);
    pickable(&mut app);
    let live = app.world().resource::<Library>().sets.named("1.46b").expect("the live set loads");
    app.world_mut().resource_mut::<Library>().db = live;
    let setup = setup(&app, optcg_play::session::First::Me, 1);
    send(&mut app, optcg_app::UiCommand::Start(setup));
    updates(&mut app, 3);
    app
}

/// Everything the page shows, with no uid in it: its words, its pictures by card, its buttons, whether a window is up.
fn signature(app: &mut App) -> Vec<String> {
    let mut out = Vec::new();
    let mut q = app.world_mut().query::<&Text>();
    out.extend(q.iter(app.world()).map(|t| format!("text {}", t.0)));
    let mut q = app.world_mut().query::<&optcg_app::CardNode>();
    out.extend(q.iter(app.world()).map(|n| format!("card {} {}", n.card.0, n.uid.is_some())));
    let mut q = app.world_mut().query::<&optcg_app::OptionButton>();
    out.extend(q.iter(app.world()).map(|b| format!("button {}", b.index)));
    let mut q = app.world_mut().query_filtered::<Entity, With<PopUpWindow>>();
    out.push(format!("windows {}", q.iter(app.world()).count()));
    out.sort();
    out
}

fn show(app: &mut App, game: Game, seat_plays: impl FnOnce(&mut Session)) -> Vec<String> {
    play_mut(app).session = Session::around(game, ME);
    play_mut(app).speed = optcg_app::BotSpeed::Step;
    seat_plays(&mut play_mut(app).session);
    play_mut(app).selected = None;
    play_mut(app).dirty = true;
    updates(app, 3);
    signature(app)
}

#[test]
fn the_page_does_not_tell_which_like_card_of_the_ai_was_used() {
    let wanted: usize = std::env::var("WINDOW_TWINS").ok().and_then(|v| v.parse().ok()).unwrap_or(80);
    let dir = TempDir::new("window-twin");
    let mut app = fresh_page(&dir.0);
    let db = app.world().resource::<Library>().db.clone();
    let list: Vec<String> = std::fs::read_to_string(optcg_cards::repo_path("engine/cards/tested-1.46b.txt"))
        .expect("the tested list")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let (mut twins, mut windows, mut failures) = (0usize, 0usize, Vec::new());
    'games: for seed in 0..2_000u64 {
        let mut r = Rng::new(seed * 7919 + 11);
        let mut g = new_game_unchecked(Arc::clone(&db), decks(&db, &list, &mut r), if seed % 2 == 0 { Seat::P0 } else { Seat::P1 }, seed);
        let mut bots = RandomBot::pair(seed);
        let mut n = 0u64;
        while g.outcome().is_none() && n < 400 {
            let actor = g.decision().actor;
            let opts = g.decision().options.clone();
            let a = opts[bots[actor.index()].choose(&g.view(actor), &opts)];
            if actor == ME.other()
                && let Some(u) = used(&g, &a)
                && r.below(3) == 0
                && let Some(&v) = like(&g, u).first()
                && g.decision().options.contains(&swap(a, u, v))
            {
                let (mut g1, mut g2) = (g.clone(), g.clone());
                let before_hand: Vec<(Uid, CardIdx)> = g.zone(Seat::P1, ZoneKind::Hand);
                let (b, a2) = (g1.apply(&a).is_ok(), g2.apply(&swap(a, u, v)).is_ok());
                if b && a2 {
                    let (d1, d2) = (format!("{:?} {:?}", g1.decision().actor, g1.decision().labels), format!("{:?} {:?}", g2.decision().actor, g2.decision().labels));
                    let s1 = show(&mut app, g1, |_| {});
                    let s2 = show(&mut app, g2, |_| {});
                    windows += usize::from(s1.iter().any(|l| l == "windows 1"));
                    twins += 1;
                    if twins.is_multiple_of(100) {
                        drop(std::mem::replace(&mut app, fresh_page(&dir.0)));
                    }
                    if s1 != s2 && failures.len() < 3 {
                        let only: Vec<&String> = s1.iter().filter(|l| !s2.contains(l)).chain(s2.iter().filter(|l| !s1.contains(l))).collect();
                        failures.push(format!("seed {seed} move {n} {a:?} u {u} v {v} hand {before_hand:?}: {only:?}\n g1 {d1}\n g2 {d2}"));
                    }
                    if twins >= wanted {
                        break 'games;
                    }
                }
            }
            g.apply(&a).expect("an offered move");
            n += 1;
        }
    }
    println!("{twins} twins compared on the screen, {windows} with a window up");
    assert!(twins >= wanted.min(40), "{twins} twins");
    assert!(failures.is_empty(), "the page told the twins apart:\n{}", failures.join("\n"));
}

/// A window never shows a hidden card: at every position of mine where a window is up (a search, a put-back, a pick,
/// a [Trigger]), and with the look into either trash open, the page reads the same for every way the cards I can't
/// know could lie. `Game::seat_copy` deals them again at random, so two copies are two such ways. `WINDOW_SHOTS` sets
/// how many windows (default 120).
#[test]
fn a_window_never_shows_a_hidden_card() {
    use optcg_app::{UiCommand, Whose};
    let wanted: usize = std::env::var("WINDOW_SHOTS").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
    let dir = TempDir::new("window-hidden");
    let mut app = fresh_page(&dir.0);
    let db = app.world().resource::<Library>().db.clone();
    let list: Vec<String> = std::fs::read_to_string(optcg_cards::repo_path("engine/cards/tested-1.46b.txt"))
        .expect("the tested list")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let (mut windows, mut looks, mut failures, mut sensitive) = (0usize, 0usize, Vec::new(), false);
    'games: for seed in 0..3_000u64 {
        let mut r = Rng::new(seed * 104_729 + 5);
        let mut g = new_game_unchecked(Arc::clone(&db), decks(&db, &list, &mut r), if seed % 2 == 0 { Seat::P0 } else { Seat::P1 }, seed);
        let mut bots = RandomBot::pair(seed);
        let mut n = 0u64;
        while g.outcome().is_none() && n < 400 {
            let actor = g.decision().actor;
            let opts = g.decision().options.clone();
            let a = opts[bots[actor.index()].choose(&g.view(actor), &opts)];
            if actor == ME && Session::around(g.clone(), ME).board(false).popup.is_some() {
                let (c1, c2) = (g.seat_copy(ME, seed * 31 + n), g.seat_copy(ME, seed * 37 + n + 1));
                let look = n.is_multiple_of(3);
                let mut sig = |game: Game| {
                    let s = show(&mut app, game, |_| {});
                    if look {
                        send(&mut app, UiCommand::ShowTrash(Some(Whose::Bots)));
                        updates(&mut app, 3);
                        let with_look = signature(&mut app);
                        send(&mut app, UiCommand::ShowTrash(None));
                        updates(&mut app, 2);
                        return [s, with_look].concat();
                    }
                    s
                };
                let (s1, s2) = (sig(c1), sig(c2));
                if !sensitive {
                    // The check can fail: with Show everything on the page does read the hidden cards.
                    play_mut(&mut app).show_all = true;
                    play_mut(&mut app).dirty = true;
                    updates(&mut app, 3);
                    sensitive = signature(&mut app) != s1;
                    play_mut(&mut app).show_all = false;
                }
                windows += 1;
                looks += usize::from(look);
                if windows.is_multiple_of(100) {
                    drop(std::mem::replace(&mut app, fresh_page(&dir.0)));
                }
                if s1 != s2 && failures.len() < 3 {
                    let only: Vec<&String> = s1.iter().filter(|l| !s2.contains(l)).chain(s2.iter().filter(|l| !s1.contains(l))).collect();
                    failures.push(format!("seed {seed} move {n}: {only:?}"));
                }
                if windows >= wanted {
                    break 'games;
                }
            }
            g.apply(&a).expect("an offered move");
            n += 1;
        }
    }
    println!("{windows} windows compared on the screen, {looks} of them with a trash look open");
    assert!(windows >= wanted.min(40), "{windows} windows");
    assert!(sensitive, "the signature reads hidden cards when Show everything is on");
    assert!(failures.is_empty(), "a window told the twins apart:\n{}", failures.join("\n"));
}
