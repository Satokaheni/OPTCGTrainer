//! The pop-up window as data (ruling R58): which moments open it, and what it holds.

mod common;

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind};
use optcg_core::bot::RandomBot;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, Uid, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;
use optcg_play::popup::{PopUp, PopUpKind, SearchStep, bot_window};
use optcg_play::session::Session;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character that is not {Cross Guild}.
const FILLER: &str = "OP02-060";
/// OP09-057 Cross Guild: "[Main] Look at 4 cards from the top of your deck; reveal up to 1
/// {Cross Guild} type card and add it to your hand. Then, place the rest at the bottom of your
/// deck in any order."
const CROSS_GUILD: &str = "OP09-057";
/// OP09-051 Buggy, a {Cross Guild} Character.
const BUGGY: &str = "OP09-051";
/// OP10-067 Senor Pink: "[On Play] DON!! −1: Add up to 1 purple Event with a cost of 5 or less
/// from your trash to your hand." Mr. 1 (OP02-063) has the same effect but no steps in the card
/// data, so the engine offers no pick for it.
const PINK: &str = "OP10-067";
/// A purple Event of cost 1, and a green Event of cost 2.
const PURPLE_EVENT: &str = "EB01-038";
const GREEN_EVENT: &str = "EB01-019";

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

/// Whether `seat` may know which card `uid` is: its identity is known to them, or it lies in an
/// open area.
fn known(g: &Game, seat: Seat, uid: Uid) -> bool {
    let owner = g.card(uid).owner;
    g.card(uid).known[seat.index()].identity
        || ZoneKind::ALL
            .into_iter()
            .filter(|z| z.is_open())
            .any(|z| g.zone(owner, z).iter().any(|&(u, _)| u == uid))
}

/// `seat`'s window. Every time it is asked for, the window's source and cards are boxes the board
/// draws, and every card of it that has a uid is one `seat` may know.
fn window(g: &Game, seat: Seat) -> Option<PopUp> {
    let board = build_board(g, seat, false);
    let popup = board.popup.clone();
    for card in popup.iter().flat_map(|p| p.source.iter().chain(&p.cards)) {
        assert!(
            board.boxes().any(|b| b == card),
            "{} is a box of the board",
            card.name
        );
        if let Some(uid) = card.uid {
            assert!(
                known(g, seat, uid),
                "{} ({uid}) is unknown to {seat:?}",
                card.name
            );
        }
    }
    assert!(
        popup.is_none() || board.my_decision,
        "the window is open only while I decide"
    );
    popup
}

fn labels(g: &Game, seat: Seat) -> Vec<String> {
    my_options(g, seat).into_iter().map(|o| o.label).collect()
}

fn index_of(g: &Game, seat: Seat, label: &str) -> usize {
    my_options(g, seat)
        .into_iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("no option {label:?} in {:?}", labels(g, seat)))
        .index
}

fn buggy_scenario() -> Scenario {
    Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
}

/// Cross Guild in `seat`'s hand, `top` on top of their deck, played: the game waits at the pick.
fn cross_guild(seat: Seat, top: [&str; 5]) -> Game {
    let mut g = buggy_scenario()
        .turn(3 + u32::from(seat == P1), seat)
        .hand(seat, &[CROSS_GUILD])
        .deck(seat, &top)
        .build();
    let event = uid(&g, seat, ZoneKind::Hand, CROSS_GUILD);
    act(
        &mut g,
        Action::Activate {
            card: event,
            choice: 0,
        },
    );
    assert_eq!(g.decision().actor, seat);
    g
}

const SEARCH_TITLE: &str = "Cross Guild's effect · the top 4 cards of your deck";
const SEARCH_FLOW: &str = "Deck → Hand up to 1 · The rest → Bottom of deck";

#[test]
fn a_search_opens_the_window_then_puts_the_rest_back() {
    let mut g = cross_guild(P0, [BUGGY, FILLER, FILLER, FILLER, FILLER]);
    let buggy = uid(&g, P0, ZoneKind::Deck, BUGGY);
    let p = window(&g, P0).expect("the search opens the window");
    assert_eq!(p.kind, PopUpKind::Search);
    assert_eq!(p.title, SEARCH_TITLE);
    assert_eq!(p.flow.as_deref(), Some(SEARCH_FLOW));
    assert_eq!(p.step, Some(SearchStep::Choose));
    assert_eq!(
        p.source.as_ref().map(|c| c.name.as_str()),
        Some("Cross Guild")
    );
    let look = g.shown_to(P0);
    assert_eq!(look.len(), 4);
    assert_eq!(p.cards.iter().map(|c| c.uid).collect::<Vec<_>>(), {
        look.iter().map(|&u| Some(u)).collect::<Vec<_>>()
    });
    let take = p.take.expect("a search takes cards");
    assert_eq!(take.offered, [buggy]);
    assert_eq!((take.most, take.exact), (1, false));
    assert_eq!(take.verb, "Take to hand");
    assert_eq!(take.none, Some(index_of(&g, P0, "Done choosing")));
    assert_eq!(p.trigger, None);

    act(&mut g, Action::Pick(buggy));
    let board = build_board(&g, P0, false);
    assert!(board.arrange.is_some(), "the rest is put back next");
    let p = window(&g, P0).expect("the put-back opens the window");
    assert_eq!(p.kind, PopUpKind::PutBack);
    assert_eq!(p.title, SEARCH_TITLE);
    assert_eq!(p.flow.as_deref(), Some(SEARCH_FLOW));
    assert_eq!(p.step, Some(SearchStep::Order));
    assert!(p.cards.is_empty(), "Board::arrange holds the cards");
    assert_eq!(p.take, None);
}

#[test]
fn a_search_with_nothing_to_take_goes_to_the_put_back() {
    let mut g = cross_guild(P0, [FILLER; 5]);
    let p = window(&g, P0).expect("the search opens the window");
    assert_eq!(p.kind, PopUpKind::Search);
    assert_eq!(p.cards.len(), 4, "all four are shown");
    let take = p.take.expect("a search takes cards");
    assert!(take.offered.is_empty());
    let done = index_of(&g, P0, "Done choosing");
    assert_eq!(take.none, Some(done));

    let done_action = g.decision().options[done];
    act(&mut g, done_action);
    let p = window(&g, P0).expect("the put-back opens the window");
    assert_eq!(p.kind, PopUpKind::PutBack);
    assert_eq!(p.step, Some(SearchStep::Order));
}

/// OP09-096 "[Main] Look at 3 cards from the top of your deck; reveal up to 1 {Blackbeard Pirates}
/// type card ... and add it to your hand. Then, trash the rest." Nothing is put back, so there is
/// no second step. Avalo Pizarro (OP09-082) is a {Blackbeard Pirates} Character.
const LOOK_AND_TRASH: &str = "OP09-096";
const PIZARRO: &str = "OP09-082";

#[test]
fn a_search_that_puts_nothing_back_has_no_steps() {
    let mut g = Scenario::new(real_db(), ["OP09-081", "OP17-039"])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .don(P1, 10, 0, 0)
        .turn(3, P0)
        .hand(P0, &[LOOK_AND_TRASH])
        .deck(P0, &[PIZARRO, FILLER, FILLER, FILLER, FILLER])
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, LOOK_AND_TRASH);
    act(&mut g, Action::Activate { card: event, choice: 0 });
    let p = window(&g, P0).expect("the search opens the window");
    assert_eq!(p.kind, PopUpKind::Search);
    assert_eq!(p.step, None, "nothing is put back, so there is no steps line");
    assert_eq!(p.flow.as_deref(), Some("Deck → Hand up to 1"));
    assert_eq!(p.cards.len(), 3);
}

/// The position of `trigger_tray_title_follows_the_trigger`: P0 attacks P1's Leader, and P1's top
/// Life card has a [Trigger].
fn trigger_asked() -> Game {
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .field(P0, &[FILLER])
        .life(P1, &["OP06-058", FILLER])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .build();
    let attacker = g.zone(P0, ZoneKind::Leader)[0].0;
    let leader = g.zone(P1, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Attack(attacker));
    act(&mut g, Action::Pick(leader));
    for kind in [ButtonKind::NoBlocker, ButtonKind::ResolveAttack] {
        act(&mut g, Action::Button { kind, choice: -1 });
    }
    assert_eq!(g.decision().actor, P1, "the Life card's owner is asked");
    g
}

#[test]
fn a_trigger_opens_the_window() {
    let mut g = trigger_asked();
    let p = window(&g, P1).expect("the Life card opens the window");
    assert_eq!(p.kind, PopUpKind::Trigger);
    assert_eq!(p.title, "Life card: use its [Trigger]?");
    assert_eq!(p.source, None);
    assert_eq!(p.cards.len(), 1);
    assert_eq!((p.flow.clone(), p.step, p.take.clone()), (None, None, None));
    let choice = p.trigger.expect("the two buttons");
    let options = my_options(&g, P1);
    assert!(matches!(
        options[choice.use_it].action,
        Action::Button {
            kind: ButtonKind::Trigger,
            ..
        }
    ));
    assert!(matches!(
        options[choice.dont].action,
        Action::Button {
            kind: ButtonKind::NoTrigger,
            ..
        }
    ));
    assert_eq!(window(&g, P0), None, "the attacker can't see it");

    act(&mut g, options[choice.use_it].action);
    for seat in [P1, P0] {
        let after = window(&g, seat);
        assert!(
            after.is_none_or(|p| p.kind != PopUpKind::Trigger),
            "{seat:?}"
        );
    }
}

/// A trash with three cards, one of them the purple Event Senor Pink can add. Pink is played and
/// its DON!! cost paid: the game waits at the pick.
fn pink_picks(seat: Seat) -> Game {
    let mut g = buggy_scenario()
        .turn(3 + u32::from(seat == P1), seat)
        .hand(seat, &[PINK])
        .trash(seat, &[PURPLE_EVENT, FILLER, GREEN_EVENT])
        .build();
    let pink = uid(&g, seat, ZoneKind::Hand, PINK);
    act(&mut g, Action::Deploy(pink));
    for _ in 0..6 {
        if window(&g, seat).is_some_and(|p| p.kind == PopUpKind::TrashPick) {
            return g;
        }
        let options = my_options(&g, seat);
        let go = options
            .iter()
            .find(|o| !matches!(o.action, Action::Button { kind: ButtonKind::Cancel, .. }))
            .unwrap_or_else(|| panic!("an option: {options:?}"));
        act(&mut g, go.action);
    }
    panic!("never reached the trash pick: {:?}", labels(&g, seat));
}

#[test]
fn a_trash_pick_shows_the_whole_trash() {
    let g = pink_picks(P0);
    let p = window(&g, P0).expect("the trash pick opens the window");
    assert_eq!(p.kind, PopUpKind::TrashPick);
    assert_eq!(p.title, "Senor Pink's effect · your trash");
    assert_eq!(p.flow.as_deref(), Some("Trash → Hand up to 1"));
    assert_eq!(p.step, None);
    let trash = g.zone(P0, ZoneKind::Trash);
    assert_eq!(trash.len(), 3);
    assert_eq!(
        p.cards.iter().map(|c| c.uid).collect::<Vec<_>>(),
        trash.iter().map(|&(u, _)| Some(u)).collect::<Vec<_>>(),
        "the three, in trash order, each with a uid"
    );
    let purple = uid(&g, P0, ZoneKind::Trash, PURPLE_EVENT);
    let take = p.take.expect("a trash pick takes cards");
    assert_eq!(take.offered, [purple]);
    assert_eq!((take.most, take.exact), (1, false));
    assert_eq!(take.verb, "Take to hand");
}

#[test]
fn a_reveal_opens_no_window() {
    let mut g = Scenario::new(real_db(), ["OP17-039", "OP09-042"])
        .turn(3, P0)
        .hand(P0, &[FILLER])
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .build();
    let leader = g.zone(P0, ZoneKind::Leader)[0].0;
    let theirs = g.zone(P1, ZoneKind::Leader)[0].0;
    act(&mut g, Action::Attack(leader));
    act(&mut g, Action::Pick(theirs));
    for _ in 0..8 {
        if labels(&g, P0).iter().any(|l| l == "Confirm the reveal") {
            break;
        }
        let options = my_options(&g, P0);
        let go = options
            .iter()
            .find(|o| o.label.starts_with("Trash "))
            .or_else(|| options.first())
            .expect("an option");
        act(&mut g, go.action);
    }
    assert!(
        labels(&g, P0).iter().any(|l| l == "Confirm the reveal"),
        "{:?}",
        labels(&g, P0)
    );
    let board = build_board(&g, P0, false);
    assert!(board.tray.is_some(), "the revealed card is on the tray");
    assert_eq!(window(&g, P0), None);
}

#[test]
fn the_bots_moments_open_no_window() {
    for (g, what) in [
        (cross_guild(P1, [BUGGY, FILLER, FILLER, FILLER, FILLER]), "search"),
        (pink_picks(P1), "trash pick"),
    ] {
        for show_all in [false, true] {
            assert_eq!(build_board(&g, P0, show_all).popup, None, "{what} {show_all}");
        }
        assert!(window(&g, P1).is_some(), "{what}: the bot's seat sees its own");
    }

    let mut g = cross_guild(P1, [BUGGY, FILLER, FILLER, FILLER, FILLER]);
    let buggy = uid(&g, P1, ZoneKind::Deck, BUGGY);
    act(&mut g, Action::Pick(buggy));
    assert!(build_board(&g, P1, false).arrange.is_some());
    for show_all in [false, true] {
        assert_eq!(build_board(&g, P0, show_all).popup, None, "put-back {show_all}");
    }
    assert_eq!(window(&g, P1).map(|p| p.kind), Some(PopUpKind::PutBack));
}

/// Both seats' windows over whole games: every card in one is known to its seat, and the moments
/// four moments came up.
#[test]
fn the_window_shows_only_known_cards() {
    let mut opened = std::collections::BTreeMap::new();
    for seed in 1..=12 {
        let mut g = common::fresh_game(if seed % 2 == 0 { P0 } else { P1 }, seed);
        let mut bots = RandomBot::pair(seed);
        for _ in 0..1500 {
            if g.outcome().is_some() {
                break;
            }
            for seat in Seat::BOTH {
                if let Some(p) = window(&g, seat) {
                    *opened.entry(format!("{:?}", p.kind)).or_insert(0) += 1;
                }
            }
            let actor = g.decision().actor;
            let pick = bots[actor.index()].choose(&g.view(actor), &g.decision().options);
            let action = g.decision().options[pick];
            g.apply(&action).expect("an offered option is accepted");
        }
    }
    for kind in ["Search", "PutBack", "Trigger", "TrashPick"] {
        assert!(opened.contains_key(kind), "{kind} never opened: {opened:?}");
    }
}

#[test]
fn the_bots_window_is_zachs_view_of_its_search_and_trash_pick() {
    let g = cross_guild(P1, [BUGGY, FILLER, FILLER, FILLER, FILLER]);
    let search = bot_window(&g, P0, true).expect("the bot's search opens a window");
    assert_eq!(search.kind, PopUpKind::Search);
    assert_eq!(search.title, "Cross Guild's effect · the top 4 cards of the AI's deck");
    assert_eq!(bot_window(&g, P0, false), None);
    assert_eq!(bot_window(&g, P1, true), None, "Zach's own moment is not the bot's");

    let g = pink_picks(P1);
    let pick = bot_window(&g, P0, true).expect("the bot's trash pick opens a window");
    assert_eq!(pick.kind, PopUpKind::TrashPick);
    assert!(pick.title.ends_with("the AI's trash"), "{}", pick.title);
    assert_eq!(pick.take.as_ref().map(|t| t.none), Some(None));
}

#[test]
fn the_bots_put_back_stays_in_the_banner() {
    let mut g = cross_guild(P1, [BUGGY, FILLER, FILLER, FILLER, FILLER]);
    let buggy = uid(&g, P1, ZoneKind::Deck, BUGGY);
    act(&mut g, Action::Pick(buggy));
    assert!(build_board(&g, P1, false).arrange.is_some());
    assert_eq!(bot_window(&g, P0, true), None);
}

/// Gecko Moria (PRB02-013) plays a Character from my trash while my area has five: I choose which of
/// them to trash. They lie on the table, so no window stands over it, and each has its option. Until
/// 2026-12-20 the window of the trash stayed up, with a button that could send none of them.
#[test]
fn making_room_for_a_card_an_effect_plays_has_no_window() {
    use optcg_core::testing::Scenario;
    let db = optcg_cards::testing::set_db("1.46b");
    let g = Scenario::new(db, ["OP06-080", "OP17-039"])
        .turn(5, Seat::P0)
        .deck(Seat::P0, &["OP02-060"; 10])
        .deck(Seat::P1, &["OP02-060"; 10])
        .hand(Seat::P0, &["PRB02-013"])
        .field(Seat::P0, &["OP07-054", "OP06-051", "OP10-052", "OP15-040"])
        .trash(Seat::P0, &["OP15-084", "OP02-060"])
        .don(Seat::P0, 10, 0, 0)
        .build();
    let mut s = Session::around(g, Seat::P0);
    for _ in 0..12 {
        let options = s.options();
        if options.iter().any(|o| o.label.ends_with(" to make room")) {
            break;
        }
        let i = options
            .iter()
            .position(|o| matches!(o.action, Action::Deploy(_) | Action::Pick(_)))
            .unwrap_or(0);
        s.choose(s.serial(), i).expect("an option");
    }
    let rooms: Vec<_> = s.options().into_iter().filter(|o| o.label.ends_with(" to make room")).collect();
    assert_eq!(rooms.len(), 5, "{:?}", s.options().iter().map(|o| o.label.clone()).collect::<Vec<_>>());
    let board = s.board(false);
    assert!(board.popup.is_none(), "{:?}", board.popup.map(|p| p.title));
    let mine: Vec<_> = board.me.characters.iter().filter_map(|c| c.uid).collect();
    assert!(rooms.iter().all(|o| o.card.is_some_and(|u| mine.contains(&u))), "each is a Character on my table");
    assert!(board.step.is_some_and(|l| l.text.ends_with("so trash 1 of your Characters to make room.")));
}

/// `data/card_text_1.46b.jsonl`, OP14-044 Edward.Newgate: "[On Play] Reveal 1 card from the top of your deck.
/// If that card's type includes "Whitebeard Pirates", draw 2 cards and trash 1 card from your hand." The
/// revealed card is drawn, so at the trash it lies in my hand: no window of cards I look at stands open,
/// asking for hand cards it doesn't hold.
#[test]
fn a_revealed_card_that_was_drawn_leaves_no_window_at_the_trash_step() {
    let mut g = buggy_scenario()
        .turn(3, P0)
        .hand(P0, &["OP14-044", FILLER])
        .deck(P0, &["OP14-044", FILLER, FILLER, FILLER])
        .build();
    let newgate = uid(&g, P0, ZoneKind::Hand, "OP14-044");
    act(&mut g, Action::Deploy(newgate));
    assert!(labels(&g, P0).iter().all(|l| l.starts_with("Trash ")), "{:?}", labels(&g, P0));
    assert!(window(&g, P0).is_none(), "the revealed card is in my hand now");
}

/// Whatever a window asks me to choose, it holds: its button sends only cards that lie in it.
#[test]
fn every_card_a_window_asks_for_lies_in_it() {
    use optcg_cards::{CardIdx, CardKind, CardSets, DeckFormat, DeckList, fits_leader, idle_under, problems, repo_path};
    use optcg_core::rng::Rng;
    use optcg_play::decks::DeckFile;
    use optcg_play::session::{First, GameSetup, Waiting};
    let db = CardSets::find(&repo_path("")).named("1.46b").expect("the newest set");
    let tested = std::fs::read_to_string(repo_path("engine/cards/tested-1.46b.txt")).expect("the tested list");
    let all: Vec<CardIdx> = (0..db.len() as u16).map(CardIdx).filter(|&i| tested.lines().any(|l| l.trim() == db.def(i).id)).collect();
    let leaders: Vec<CardIdx> = all.iter().copied().filter(|&i| db.def(i).kind == CardKind::Leader).collect();
    let deck = |r: &mut Rng| loop {
        let l = db.def(leaders[r.below(leaders.len() as u32) as usize]);
        let mut pool: Vec<CardIdx> = all
            .iter()
            .copied()
            .filter(|&i| fits_leader(l, db.def(i), DeckFormat::Unlimited, &db) && !idle_under(l, db.def(i)))
            .collect();
        r.shuffle(&mut pool);
        let mut list = DeckList { leader: Some(l.id.clone()), format: DeckFormat::Unlimited, ..DeckList::default() };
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
            break DeckFile { name: l.id.clone(), text: list.copy_text() };
        }
    };
    let mut windows = 0;
    for seed in 0..500u64 {
        let mut r = Rng::new(seed * 31 + 7);
        let setup = GameSetup { mine: deck(&mut r), bots: deck(&mut r), me: Seat::P0, first: First::CoinFlip, seed };
        let mut s = Session::start(db.clone(), &setup, 0).unwrap_or_else(|e| panic!("{e}"));
        for _ in 0..1500 {
            match s.waiting() {
                Waiting::Over(_) => break,
                Waiting::Bot => {
                    s.bot_move();
                }
                Waiting::Me => {
                    if s.play_at_once() {
                        continue;
                    }
                    let options = s.options();
                    let board = s.board(false);
                    if let Some(window) = &board.popup
                        && let Some(take) = &window.take
                    {
                        windows += 1;
                        for uid in &take.offered {
                            assert!(
                                window.cards.iter().any(|c| c.uid == Some(*uid)),
                                "seed {seed}, move {}: \"{}\" asks for a card it doesn't hold: {:?}",
                                s.serial(),
                                window.title,
                                options.iter().map(|o| o.label.clone()).collect::<Vec<_>>()
                            );
                        }
                    }
                    let i = r.below(options.len() as u32) as usize;
                    s.choose(s.serial(), options[i].index).expect("an option");
                }
            }
        }
    }
    assert!(windows > 300, "{windows} windows");
}

// ---- board-hand: a "hand or trash" window ----

const KOALA: &str = "ST35-004";
const BELO_BETTY: &str = "OP12-090";
const GINNY: &str = "EB04-045";
const LEADERS: [&str; 2] = ["OP17-039", "OP09-042"];

/// Koala (ST35-004) just played by `actor`, with Belo Betty in its hand and `FILLER`, Ginny, `FILLER` in its trash,
/// answered until the "from your hand or trash" step offers Betty. Returns the game and Betty's uid.
fn koala_offers_betty(actor: Seat) -> (Game, Uid) {
    let mut g = Scenario::new(real_db(), LEADERS)
        .turn(3, actor)
        .hand(actor, &[KOALA, BELO_BETTY])
        .don(actor, 10, 0, 0)
        .life(actor, &[FILLER, FILLER])
        .life(actor.other(), &[FILLER, FILLER])
        .trash(actor, &[FILLER, GINNY, FILLER])
        .deck(actor, &[FILLER; 8])
        .deck(actor.other(), &[FILLER; 8])
        .build();
    let koala = uid(&g, actor, ZoneKind::Hand, KOALA);
    let betty = uid(&g, actor, ZoneKind::Hand, BELO_BETTY);
    act(&mut g, Action::Deploy(koala));
    for _ in 0..10 {
        if g.decision().options.contains(&Action::Pick(betty)) {
            return (g, betty);
        }
        let pick = g.decision().options.iter().find(|a| !matches!(a, Action::EndTurn)).cloned().expect("an option");
        act(&mut g, pick);
    }
    panic!("Koala never offered Belo Betty");
}

/// My own window offers my hand card with the trash's: marks, title and line say so. Both seats.
#[test]
fn my_hand_or_trash_window_marks_both_zones_and_names_both() {
    for me in [P0, P1] {
        let (g, betty) = koala_offers_betty(me);
        let board = Session::around(g, me).board(false);
        let w = board.popup.expect("a window");
        assert_eq!(w.kind, PopUpKind::TrashPick);
        assert_eq!(w.title, "Koala's effect · your hand and trash", "{me:?}");
        assert!(w.flow.as_deref().is_some_and(|f| f.starts_with("Hand or trash")), "{me:?}: {:?}", w.flow);
        assert_eq!(w.cards[0].uid, Some(betty), "{me:?}: my hand card is first");
        assert_eq!(w.marks.iter().find(|(u, _)| *u == betty).map(|m| m.1), Some("Hand"), "{me:?}");
        assert_eq!(w.marks.iter().filter(|m| m.1 == "Trash").count(), 3, "{me:?}: each trash card says Trash");
        assert_eq!(w.marks.len(), w.cards.len(), "{me:?}: every card is marked");
    }
}

/// The AI's window in a replay with Show everything (me = the AI) never adds the AI's hand card: no marks, her card
/// not drawn, nothing about a hand in the title. Both seats.
#[test]
fn the_ais_window_never_draws_its_hand() {
    for me in [P0, P1] {
        let ai = me.other();
        let (g, betty) = koala_offers_betty(ai);
        let w = bot_window(&g, me, true).expect("the AI's window");
        assert!(w.marks.is_empty(), "{me:?}: no marks");
        assert!(!w.cards.iter().any(|b| b.uid == Some(betty)), "{me:?}: the AI's hand card isn't drawn");
        assert!(!w.title.contains("hand"), "{me:?}: {}", w.title);
        assert!(w.flow.as_deref().is_some_and(|f| f.starts_with("Trash")), "{me:?}: {:?}", w.flow);
    }
}
