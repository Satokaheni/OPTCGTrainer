//! The twin test on Zach's own screen. The same public events twice, once with one of two like
//! cards of the bot used and once with the other: the board, the log and the options Zach is
//! offered must read the same word for word after every move. The twin test of the core crate does
//! the same for the engine's view and words; this one goes through the board and the log of the app.

#[path = "../../core/tests/common/reveal_decks.rs"]
mod reveal_decks;
#[path = "../../core/tests/common/wave4_decks.rs"]
mod wave4_decks;
#[path = "../../core/tests/common/wave5_decks.rs"]
mod wave5_decks;
#[path = "../../core/tests/common/wave6_decks.rs"]
mod wave6_decks;
#[path = "../../core/tests/common/wave7_decks.rs"]
mod wave7_decks;
#[path = "../../core/tests/common/legacy1_decks.rs"]
mod legacy1_decks;

use std::sync::Arc;

use optcg_cards::testing::set_db;
use optcg_cards::{CardDb, CardIdx, CardKind, Deck};
use optcg_core::bot::RandomBot;
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::setup::new_game_unchecked;
use optcg_core::{Action, DonSpot, Game, Seat, Uid, ZoneKind};
use optcg_play::session::{Session, Waiting};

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
        // A DON!! given to one of two like cards is told by that card.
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
    let z = zone_of(g, u)?;
    matches!(z, ZoneKind::Hand | ZoneKind::Deck | ZoneKind::Life).then_some(u)
}

/// The cards the other seat can't tell from `u`. The card whose effect is resolving is none of them: it
/// lies on the table while its effect runs, so it is known apart from the copies in the hand. One that
/// went back to the hand during its own effect (OP16-050 Miss Olive) lies among them.
fn like(g: &Game, u: Uid) -> Vec<Uid> {
    let (owner, card, zone) = (g.card(u).owner, g.card(u).card, zone_of(g, u));
    let source = g.effect().map(|e| e.card).filter(|&s| zone_of(g, s) != Some(ZoneKind::Hand));
    if source == Some(u) {
        return Vec::new();
    }
    g.zone(owner, zone.expect("an area")).into_iter().filter(|&(x, c)| x != u && c == card && Some(x) != source).map(|(x, _)| x).collect()
}


/// The board as text, the cards of the swap named alike: a number after a marker that holds a card
/// number is swapped.
fn board_text(s: &Session, u: Uid, v: Uid) -> String {
    let text = format!("{:?}", s.board(false));
    let mut out = String::new();
    let mut rest = text.as_str();
    let markers = ["uid: Some(", "attacker: ", "defender: Some(", "cards_chosen: [", "cards: ["];
    'scan: while !rest.is_empty() {
        for m in markers {
            if let Some(tail) = rest.strip_prefix(m) {
                out.push_str(m);
                let end = tail.find(|c: char| c != '-' && c != ',' && c != ' ' && !c.is_ascii_digit()).unwrap_or(tail.len());
                let swapped: Vec<String> = tail[..end]
                    .split(", ")
                    .map(|n| match n.trim().parse::<Uid>() {
                        Ok(x) if x == u => v.to_string(),
                        Ok(x) if x == v => u.to_string(),
                        _ => n.to_owned(),
                    })
                    .collect();
                out.push_str(&swapped.join(", "));
                rest = &tail[end..];
                continue 'scan;
            }
        }
        let c = rest.chars().next().unwrap();
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

fn labels(s: &Session) -> Vec<String> {
    s.options().iter().map(|o| o.label.clone()).collect()
}

/// How many warnings before an Event that would do nothing the twin games compared.
static WARNINGS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The warning of each option, as the screen would show it: its words, which use and why. A card is told by its
/// name there, never by its uid.
fn warnings(s: &Session) -> Vec<Option<(bool, optcg_core::effects::EventNothing, String)>> {
    let found: Vec<_> = s
        .options()
        .iter()
        .map(|o| s.event_warning(s.serial(), o.index, &|_| None).map(|w| (w.counter, w.why, w.text)))
        .collect();
    WARNINGS.fetch_add(found.iter().flatten().count(), std::sync::atomic::Ordering::Relaxed);
    found
}

/// The two games are twins no more: everybody saw the same cards go to the trash in another order,
/// as the rest of a look does, which follows the places the cards had (the core crate's twin test
/// ends there too). The cards are all open then, so the order tells nothing that is hidden.
const OTHER_ORDER: &str = "the same cards went to the trash in another order";

/// The log with each run of "moved X from the hand (or the deck) to the trash" lines in order.
fn with_trash_runs_sorted(log: &[String]) -> Vec<String> {
    let trashed = |l: &String| l.ends_with(" from the deck to the trash.") || l.ends_with(" from the hand to the trash.");
    let mut out = log.to_vec();
    for run in out.chunk_by_mut(|a, b| trashed(a) && trashed(b)) {
        run.sort();
    }
    out
}

#[test]
fn only_the_order_of_cards_that_lie_open_in_the_trash_ends_a_twin_game() {
    let log = |lines: &[&str]| with_trash_runs_sorted(&lines.iter().map(|l| (*l).to_owned()).collect::<Vec<_>>());
    let (nami, zoro) = ("You moved Nami from the deck to the trash.", "You moved Zoro from the deck to the trash.");
    assert_eq!(log(&[nami, zoro, "It ended."]), log(&[zoro, nami, "It ended."]));
    assert_ne!(log(&[nami, zoro]), log(&[nami, nami]), "another card");
    assert_ne!(log(&[nami, "It ended.", zoro]), log(&[zoro, "It ended.", nami]), "not one after the other");
    let (a, b) = ("You put Nami at the bottom of your deck.", "You put a card at the bottom of your deck.");
    assert_ne!(log(&[a, b]), log(&[b, a]), "a hidden place: the order tells something");
}

fn same(s1: &Session, s2: &Session, u: Uid, v: Uid, from: usize) -> Result<(), String> {
    let (l1, l2): (Vec<_>, Vec<_>) = (s1.log().iter().skip(from).map(|l| l.text.clone()).collect(), s2.log().iter().skip(from).map(|l| l.text.clone()).collect());
    if l1 != l2 && with_trash_runs_sorted(&l1) == with_trash_runs_sorted(&l2) {
        return Err(OTHER_ORDER.to_owned());
    }
    if l1 != l2 {
        return Err(format!("the log differs:\n{l1:?}\n{l2:?}"));
    }
    let (b1, b2) = (board_text(s1, u, u), board_text(s2, u, v));
    if b1 != b2 {
        let at = b1.chars().zip(b2.chars()).position(|(a, b)| a != b).unwrap_or(0);
        let lo = at.saturating_sub(120);
        return Err(format!("the board differs near:\n{}\n{}", b1.chars().skip(lo).take(300).collect::<String>(), b2.chars().skip(lo).take(300).collect::<String>()));
    }
    if labels(s1) != labels(s2) {
        return Err(format!("the options differ: {:?} / {:?}", labels(s1), labels(s2)));
    }
    if warnings(s1) != warnings(s2) {
        return Err(format!("the warnings differ: {:?} / {:?}", warnings(s1), warnings(s2)));
    }
    Ok(())
}

/// A twin from a hand goes on for `steps` moves. From a deck or the Life cards it goes on for a few
/// only: the like copy left behind lies in another place, so later draws and looks may show another
/// card, which Zach is then rightly told. The core crate's twin test follows those as long as the
/// public state is the same.
fn twin(at: &Game, a: Action, u: Uid, v: Uid, seed: u64, steps: usize) -> Result<Option<usize>, String> {
    if !at.decision().options.contains(&swap(a, u, v)) {
        return Ok(None);
    }
    let (mut s1, mut s2) = (Session::around(at.clone(), ME), Session::around(at.clone(), ME));
    let mut bots = RandomBot::pair(seed);
    let mut done = 0;
    let mut action = Some(a);
    loop {
        let from = s1.log().len();
        let bot_turn = matches!(s1.waiting(), Waiting::Bot);
        let a = match action.take() {
            Some(a) => a,
            None => {
                let actor = s1.game().decision().actor;
                let opts = s1.game().decision().options.clone();
                opts[bots[actor.index()].choose(&s1.game().view(actor), &opts)]
            }
        };
        let b = swap(a, u, v);
        let (ok1, ok2) = if bot_turn {
            (s1.bot_plays(a), s2.bot_plays(b))
        } else {
            let i = s1.game().decision().options.iter().position(|&x| x == a).unwrap();
            let j = s2.game().decision().options.iter().position(|&x| x == b);
            let (n1, n2) = (s1.serial(), s2.serial());
            (s1.choose(n1, i).is_ok(), j.is_some_and(|j| s2.choose(n2, j).is_ok()))
        };
        if !ok1 || !ok2 {
            return Ok(Some(done));
        }
        match same(&s1, &s2, u, v, from) {
            Err(m) if m == OTHER_ORDER => return Ok(Some(done)),
            other => other.map_err(|m| format!("after {done} moves: {m}"))?,
        }
        done += 1;
        if done >= steps || s1.game().outcome().is_some() || matches!(s1.waiting(), Waiting::Over(_)) {
            return Ok(Some(done));
        }
    }
}

fn decks(db: &Arc<CardDb>, list: &[String], r: &mut Rng) -> [Deck; 2] {
    let ok = |i: CardIdx| {
        let d = db.def(i);
        d.unsupported.is_empty() && !d.actions.is_empty() && list.contains(&d.id)
    };
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| ok(i)).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let cards: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind != CardKind::Leader).collect();
    // A Leader with fewer than 13 listed cards (the yellow one) gets cards without an effect too.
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


type Decks = fn(&Arc<CardDb>, &[String], &mut Rng) -> [Deck; 2];

fn the_screen_twins(decks: Decks) {
    let games: u64 = std::env::var("TWIN_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let db = set_db("1.46b");
    let list: Vec<String> = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cards/tested-1.46b.txt"))
        .expect("the tested list")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    let (mut twins, mut moves, mut failures) = (0, 0, Vec::new());
    for seed in 0..games {
        let mut r = Rng::new(seed * 7919 + 11);
        let mut g = new_game_unchecked(Arc::clone(&db), decks(&db, &list, &mut r), if seed % 2 == 0 { Seat::P0 } else { Seat::P1 }, seed);
        let mut bots = RandomBot::pair(seed);
        let mut n = 0u64;
        while g.outcome().is_none() && n < 500 {
            let actor = g.decision().actor;
            let opts = g.decision().options.clone();
            let a = opts[bots[actor.index()].choose(&g.view(actor), &opts)];
            // The bot's like cards only: they are the ones Zach sees on the screen.
            if actor == ME.other()
                && let Some(u) = used(&g, &a)
                && r.below(4) == 0
                && let Some(&v) = like(&g, u).first()
            {
                let steps = if zone_of(&g, u) == Some(ZoneKind::Hand) { 25 } else { 3 };
                match twin(&g, a, u, v, seed + n, steps) {
                    Ok(None) => {}
                    Ok(Some(m)) => {
                        twins += 1;
                        moves += m;
                    }
                    Err(e) if failures.len() < 5 => failures.push(format!("seed {seed} move {n} {a:?}: {e}")),
                    Err(_) => failures.push(String::new()),
                }
            }
            g.apply(&a).expect("an offered move");
            n += 1;
        }
    }
    println!("games {games} twins {twins} moves compared {moves} warnings compared {}", WARNINGS.load(std::sync::atomic::Ordering::Relaxed));
    assert!(twins > 30, "{twins} twins");
    assert!(failures.is_empty(), "{} failures, the first:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn the_screen_does_not_tell_which_like_copy_of_the_bot_was_used() {
    the_screen_twins(decks);
}

/// The same in decks full of cards that show hand cards (`RevealCard`), from every card the engine
/// plays that isn't held back: the decks are the core twin test's (one file).
#[test]
fn the_screen_does_not_tell_which_like_copy_was_used_in_reveal_decks() {
    the_screen_twins(reveal_decks::decks);
}

#[test]
fn the_screen_does_not_tell_which_like_copy_was_used_in_wave_4_decks() {
    the_screen_twins(wave4_decks::decks);
}

#[test]
fn the_screen_does_not_tell_which_like_copy_was_used_in_wave_5_decks() {
    the_screen_twins(wave5_decks::decks);
}

#[test]
fn the_screen_does_not_tell_which_like_copy_was_used_in_wave_6_decks() {
    the_screen_twins(wave6_decks::decks);
}

#[test]
fn the_screen_does_not_tell_which_like_copy_was_used_in_old_format_decks() {
    the_screen_twins(legacy1_decks::decks);
}

#[test]
fn the_screen_does_not_tell_which_like_copy_was_used_in_wave_7_decks() {
    the_screen_twins(wave7_decks::decks);
}
