//! Review Focus 1: no card Zach can't know reaches the screen. A seat copy of a game keeps every
//! card the seat knows and re-deals every card it doesn't, so a screen that reads only what the
//! seat may know is the same screen on the game and on its copy.
//!
//! The 30 games are played once, in parallel, and each named test asserts its own part of that
//! one pass.

mod common;

use std::sync::OnceLock;

use optcg_cards::Deck;
use optcg_core::Action;
use optcg_core::bot::RandomBot;
use optcg_core::effects::ORDER_BASE;
use optcg_core::rng::Rng;
use optcg_core::{Game, Phase, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;
use optcg_play::whynot::why_not_lines;

const GAMES: u64 = 30;
const CAP: usize = 1500;
/// Seat-copy seeds come from this stream and nothing else (README: never from the game's seed).
/// Each game takes one seed from it, in game order, and draws its own copy seeds from that.
const COPY_SEEDS: u64 = 0x5EA7_C0B1;
/// How many failure messages a pass keeps.
const KEPT: usize = 5;

/// Game `i`: the decks swap seats every game and the first player alternates every two games.
fn game(i: u64) -> Game {
    let db = common::db();
    let [rocks, buggy]: [Deck; 2] = common::decks(&db);
    let decks = if i.is_multiple_of(2) {
        [rocks, buggy]
    } else {
        [buggy, rocks]
    };
    let first = if (i / 2).is_multiple_of(2) {
        Seat::P0
    } else {
        Seat::P1
    };
    Game::new(db, decks, first, i).expect("Rocks and Buggy pass check_deck")
}

fn is_open(g: &Game, uid: i32) -> bool {
    let owner = g.card(uid).owner;
    ZoneKind::ALL
        .into_iter()
        .filter(|z| z.is_open())
        .any(|z| g.zone(owner, z).iter().any(|&(u, _)| u == uid))
}

/// What every check saw, over all games and both seats at every decision.
#[derive(Default)]
struct Pass {
    positions: u64,
    checks: u64,
    board_leaks: Vec<String>,
    option_leaks: Vec<String>,
    why_not_leaks: Vec<String>,
    unknown_tray_cards: Vec<String>,
    trays: u64,
    tray_cards: u64,
    arranged_cards: u64,
    /// Effect step lines shown, and buttons naming the card they pick with the step's verb.
    step_lines: u64,
    verb_picks: u64,
    step_leaks: Vec<String>,
    /// Boards with a step that picks several cards (ruling R39).
    many_picks: u64,
    /// Checks after both mulligans, and how many of them showed a difference with show-everything.
    after_mulligans: u64,
    show_all_differs: u64,
}

impl Pass {
    fn merge(&mut self, other: Pass) {
        self.positions += other.positions;
        self.checks += other.checks;
        self.trays += other.trays;
        self.tray_cards += other.tray_cards;
        self.arranged_cards += other.arranged_cards;
        self.step_lines += other.step_lines;
        self.verb_picks += other.verb_picks;
        self.many_picks += other.many_picks;
        self.after_mulligans += other.after_mulligans;
        self.show_all_differs += other.show_all_differs;
        for (mine, theirs) in [
            (&mut self.board_leaks, other.board_leaks),
            (&mut self.option_leaks, other.option_leaks),
            (&mut self.why_not_leaks, other.why_not_leaks),
            (&mut self.unknown_tray_cards, other.unknown_tray_cards),
            (&mut self.step_leaks, other.step_leaks),
        ] {
            mine.extend(theirs);
            mine.truncate(KEPT);
        }
    }
}

fn keep(list: &mut Vec<String>, message: impl FnOnce() -> String) {
    if list.len() < KEPT {
        list.push(message());
    }
}

fn play_game(i: u64, copy_seed: u64) -> Pass {
    let mut pass = Pass::default();
    let mut copies = Rng::new(copy_seed);
    let mut g = game(i);
    let mut bots = RandomBot::pair(i);
    for step in 0..CAP {
        if g.outcome().is_some() {
            break;
        }
        pass.positions += 1;
        for me in Seat::BOTH {
            let c = g.seat_copy(me, copies.next_u64());
            let (real, copy) = (build_board(&g, me, false), build_board(&c, me, false));
            let at = format!("game {i} decision {step} seat {me:?}");
            if real != copy {
                keep(&mut pass.board_leaks, || format!("{at}: the board differs"));
            }
            if my_options(&g, me) != my_options(&c, me) {
                keep(&mut pass.option_leaks, || {
                    format!("{at}: the options differ")
                });
            }
            for uid in real.boxes().filter_map(|b| b.uid) {
                if why_not_lines(&g, me, uid, false) != why_not_lines(&c, me, uid, false) {
                    keep(&mut pass.why_not_leaks, || {
                        format!("{at}: the why-not lines for {uid} differ")
                    });
                }
            }
            pass.checks += 1;
            if let Some(tray) = &real.tray {
                pass.trays += 1;
                for card in &tray.cards {
                    pass.tray_cards += 1;
                    if let Some(uid) = card.uid
                        && !(g.card(uid).known[me.index()].identity || is_open(&g, uid))
                    {
                        keep(&mut pass.unknown_tray_cards, || {
                            format!("{at}: tray card {uid} ({}) is unknown to {me:?}", card.name)
                        });
                    }
                }
            }
            for card in real.arrange.iter().flat_map(|a| &a.cards) {
                pass.arranged_cards += 1;
                if card
                    .uid
                    .is_none_or(|uid| !g.card(uid).known[me.index()].identity)
                {
                    keep(&mut pass.unknown_tray_cards, || {
                        format!(
                            "{at}: put-back card {:?} ({}) is unknown to {me:?}",
                            card.uid, card.name
                        )
                    });
                }
            }
            pass.many_picks += u64::from(real.many.is_some());
            if let Some(step) = &real.step {
                pass.step_lines += 1;
                let source = g
                    .resolving_for(me)
                    .map(|u| &g.db().def(g.card(u).card).name);
                if !source.is_some_and(|n| step.text.starts_with(&format!("{n}'s effect"))) {
                    keep(&mut pass.step_leaks, || {
                        format!(
                            "{at}: {:?} doesn't start with a card {me:?} knows",
                            step.text
                        )
                    });
                }
            }
            for o in my_options(&g, me) {
                let Action::Pick(uid) = o.action else {
                    continue;
                };
                if uid >= ORDER_BASE || o.label == "Choose a card" {
                    continue;
                }
                if !o.label.starts_with("Choose ") {
                    pass.verb_picks += 1;
                }
                let name = &g.db().def(g.card(uid).card).name;
                let known = g.card(uid).known[me.index()].identity || is_open(&g, uid);
                if !known || !o.label.contains(name.as_str()) {
                    keep(&mut pass.step_leaks, || {
                        format!("{at}: {:?} names card {uid}, known: {known}", o.label)
                    });
                }
            }
            if g.phase() != Phase::Mulligan {
                pass.after_mulligans += 1;
                if build_board(&g, me, true) != build_board(&c, me, true) {
                    pass.show_all_differs += 1;
                }
            }
        }
        let actor = g.decision().actor;
        let pick = bots[actor.index()].choose(&g.view(actor), &g.decision().options);
        let action = g.decision().options[pick];
        g.apply(&action).expect("an offered option is accepted");
    }
    assert!(
        g.outcome().is_some(),
        "game {i} ended within {CAP} decisions"
    );
    pass
}

/// All 30 games, one thread each, merged in game order.
fn pass() -> &'static Pass {
    static PASS: OnceLock<Pass> = OnceLock::new();
    PASS.get_or_init(|| {
        let mut master = Rng::new(COPY_SEEDS);
        let seeds: Vec<u64> = (0..GAMES).map(|_| master.next_u64()).collect();
        let parts: Vec<Pass> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..GAMES)
                .map(|i| {
                    let seed = seeds[i as usize];
                    scope.spawn(move || play_game(i, seed))
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("a game's checks ran"))
                .collect()
        });
        let mut all = Pass::default();
        for part in parts {
            all.merge(part);
        }
        all
    })
}

#[test]
fn screen_ignores_cards_zach_cant_know() {
    let p = pass();
    assert!(
        p.board_leaks.is_empty(),
        "the board depends on a hidden card: {:#?}",
        p.board_leaks
    );
    assert!(
        p.option_leaks.is_empty(),
        "the options depend on a hidden card: {:#?}",
        p.option_leaks
    );
    assert!(
        p.why_not_leaks.is_empty(),
        "why-not lines depend on a hidden card: {:#?}",
        p.why_not_leaks
    );
    assert!(
        p.checks > 10_000,
        "{} checks is too few to mean anything",
        p.checks
    );
}

#[test]
fn the_check_has_power() {
    let p = pass();
    assert!(
        p.after_mulligans > 10_000,
        "{} positions",
        p.after_mulligans
    );
    // Only the bot's hidden cards differ, and the bot's hand and decks are almost never the same
    // after a re-deal, so nearly every position must show a difference.
    let share = p.show_all_differs as f64 / p.after_mulligans as f64;
    assert!(
        share > POWER_FLOOR,
        "show-everything differed in {} of {} positions after the mulligans ({share:.4})",
        p.show_all_differs,
        p.after_mulligans
    );
}

/// The share of positions after both mulligans where show-everything told a game from its copy.
const POWER_FLOOR: f64 = 0.9;

#[test]
fn tray_cards_are_known_to_me() {
    let p = pass();
    assert!(
        p.unknown_tray_cards.is_empty(),
        "a tray shows a card its seat can't know: {:#?}",
        p.unknown_tray_cards
    );
    assert!(
        p.trays > 0,
        "no tray ever showed in {} positions",
        p.positions
    );
    assert!(
        p.arranged_cards > 0,
        "no put-back row ever showed in {} positions",
        p.positions
    );
}

/// Ruling R25: a step line starts with the name of a card I know, and a button that names the
/// card it picks names a card I know, with that card's own name.
#[test]
fn step_descriptions_never_name_hidden_cards() {
    let p = pass();
    assert!(
        p.step_leaks.is_empty(),
        "a step line or button names a card its seat can't know: {:#?}",
        p.step_leaks
    );
    assert!(
        p.step_lines > 500,
        "only {} step lines showed",
        p.step_lines
    );
    assert!(
        p.verb_picks > 500,
        "only {} buttons said what they do",
        p.verb_picks
    );
    assert!(
        p.many_picks > 0,
        "no step that picks several cards came up, so the board's selection went unchecked"
    );
}
