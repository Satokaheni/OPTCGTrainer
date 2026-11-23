//! What an effect step asks, in words (ruling R25), and the mulligan's name (ruling R24).

mod common;

use optcg_cards::testing::real_db;
use optcg_core::actions::Action;
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::options::my_options;
use optcg_play::session::{First, Session};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
/// Mohji, a vanilla cost-1 Character that is not {Cross Guild}.
const FILLER: &str = "OP02-060";

fn labels(g: &Game) -> Vec<String> {
    my_options(g, P0).into_iter().map(|o| o.label).collect()
}

fn line(g: &Game) -> Option<String> {
    build_board(g, P0, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn leader(g: &Game, seat: Seat) -> optcg_core::Uid {
    g.zone(seat, ZoneKind::Leader)[0].0
}

fn log_texts(s: &Session) -> Vec<String> {
    s.log().iter().map(|l| l.text.clone()).collect()
}

#[test]
fn the_mulligan_is_called_mulligan() {
    let mut s = common::start(P0, First::Me, 1);
    let mine: Vec<String> = s.options().into_iter().map(|o| o.label).collect();
    assert_eq!(mine, ["Keep this hand", "Mulligan"]);
    s.choose(s.serial(), 1).expect("Mulligan plays");
    assert!(log_texts(&s).contains(&"You: Mulligan".to_owned()));

    let mut bot_redrew = None;
    for seed in 1..40 {
        let mut s = common::start(P0, First::Bot, seed);
        assert!(s.bot_move(), "the bot mulligans first");
        let lines = log_texts(&s);
        assert!(
            lines.iter().all(|l| !l.contains("Redraw")),
            "seed {seed}: {lines:?}"
        );
        if lines.contains(&"Bot: Mulligan".to_owned()) {
            bot_redrew = Some(s);
            break;
        }
    }
    let s = bot_redrew.expect("the bot redraws in one of 39 games");
    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    assert_eq!(log_texts(&resumed), log_texts(&s), "the lines come back");
}

fn buggy() -> Scenario {
    Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
}

/// OP09-042 Buggy: "[Activate: Main] You may rest 5 of your DON!! cards and trash 1 card from
/// your hand: Play up to 1 {Cross Guild} type Character card from your hand."
#[test]
fn effect_steps_say_what_they_do() {
    let mut g = buggy().hand(P0, &[FILLER, "OP09-051"]).build();
    let filler = uid(&g, P0, ZoneKind::Hand, FILLER);
    assert_eq!(line(&g), None, "no effect asks anything in the Main phase");
    let l = leader(&g, P0);
    act(&mut g, Action::Activate { card: l, choice: 0 });
    assert_eq!(
        line(&g).as_deref(),
        Some("Buggy's effect, step 1 of 2: trash 1 card from your hand.")
    );
    let trash = labels(&g);
    for want in ["Trash Mohji", "Trash Buggy"] {
        assert!(trash.contains(&want.to_owned()), "{trash:?}");
    }
    assert!(trash.iter().all(|l| !l.starts_with("Choose")), "{trash:?}");

    act(&mut g, Action::Pick(filler));
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Buggy's effect, step 2 of 2: play up to 1 {Cross Guild} type Character card from \
             your hand."
        )
    );
    assert_eq!(labels(&g), ["Done choosing", "Play Buggy"]);

    // OP17-054 Stussy: "[On Play] Up to 1 of your opponent's Characters with a
    // base cost of 6 or less cannot attack until the end of your opponent's next End Phase."
    let mut g = buggy().hand(P0, &["OP17-054"]).field(P1, &[FILLER]).build();
    let stussy = uid(&g, P0, ZoneKind::Hand, "OP17-054");
    act(&mut g, Action::Deploy(stussy));
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Stussy's effect: stop up to 1 of your opponent's Characters with a \
             base cost of 6 or less from attacking."
        ),
        "a one-step effect has no step count"
    );
    assert_eq!(labels(&g), ["Done choosing", "Stop Mohji from attacking"]);

    // OP09-057 Cross Guild: "[Main] Look at 4 cards from the top of your deck; reveal up to 1
    // {Cross Guild} type card and add it to your hand. Then, place the rest at the bottom of your
    // deck in any order."
    let mut g = buggy()
        .hand(P0, &["OP09-057"])
        .deck(P0, &["OP09-051", FILLER, FILLER, FILLER, FILLER])
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP09-057");
    act(
        &mut g,
        Action::Activate {
            card: event,
            choice: 0,
        },
    );
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Cross Guild's effect, step 3 of 4: add up to 1 {Cross Guild} type card to your hand \
             from the cards you're looking at."
        )
    );
    assert!(
        labels(&g).contains(&"Add Buggy to your hand".to_owned()),
        "{:?}",
        labels(&g)
    );
    // Under the card it names, the button says "it" for the card.
    let add = my_options(&g, P0)
        .into_iter()
        .find(|o| o.label == "Add Buggy to your hand")
        .expect("offered");
    assert_eq!(add.short, "Add it to your hand");
    let done = my_options(&g, P0)
        .into_iter()
        .find(|o| o.label == "Done choosing")
        .expect("offered");
    assert_eq!(
        done.short, "Done choosing",
        "a button naming no card keeps its words"
    );
}

/// P-084 Buggy plays a {Cross Guild} Character into a full Character area: after the card to
/// play, one of mine is chosen to be trashed, and its button doesn't say "Play".
#[test]
fn making_room_says_so() {
    let mut g = buggy()
        .hand(P0, &["P-084", "ST25-005"])
        .field(P0, &[FILLER, FILLER, FILLER, FILLER])
        .build();
    let (p084, mohji) = (
        uid(&g, P0, ZoneKind::Hand, "P-084"),
        uid(&g, P0, ZoneKind::Hand, "ST25-005"),
    );
    act(&mut g, Action::Deploy(p084));
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Buggy's effect: play up to 1 {Cross Guild} type Character card with a cost of 6 or \
             less from your hand."
        )
    );
    act(&mut g, Action::Pick(mohji));
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Buggy's effect: your Character area is full, so trash 1 of your Characters to make room."
        )
    );
    let room = labels(&g);
    assert!(
        room.contains(&"Trash Mohji to make room".to_owned()),
        "{room:?}"
    );
    assert!(room.iter().all(|l| !l.starts_with("Play")), "{room:?}");
}

/// Zach's game: Alvida (EB05-021) played Crocodile & Mihawk, and then Alvida's "you cannot play
/// Character cards during this turn" left Crocodile & Mihawk's play step nothing to choose.
fn alvida_game(at: usize) -> Session {
    let path = optcg_cards::repo_path("engine/playtests/1794778334-buggy_user-vs-rocks.json");
    let mut playtest = optcg_play::playtest::Playtest::load(&path).expect("Zach's game loads");
    playtest.saved.choices.truncate(at);
    playtest.flags.retain(|f| f.decision <= at);
    playtest.log.clear();
    playtest.result = None;
    Session::resume(common::db(), playtest).expect("the cut game resumes")
}

#[test]
fn an_empty_choice_is_played_for_me() {
    let before = alvida_game(76);
    assert!(!before.nothing_to_choose(), "move 76 has a real choice");

    let mut s = alvida_game(77);
    let labels: Vec<String> = s.options().into_iter().map(|o| o.label).collect();
    assert_eq!(labels, ["Done choosing"]);
    assert!(s.nothing_to_choose());
    assert!(s.play_nothing_to_choose());
    assert_eq!(s.serial(), 78, "a normal recorded move");
    let last = s
        .log()
        .iter()
        .rfind(|l| l.text.contains("no card"))
        .expect("a line says so");
    assert_eq!(
        last.text,
        "Crocodile & Mihawk's effect: no card can be chosen."
    );
    assert!(!s.play_nothing_to_choose(), "once only");

    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    assert_eq!(
        log_texts(&resumed),
        log_texts(&s),
        "the line comes back on resume"
    );
}

/// Over random games of both decks on both sides: every decision of mine whose only option is
/// "Done choosing" is played for me, and no decision of the bot's ever is.
#[test]
fn only_my_empty_choices_are_played_for_me() {
    let (mut mine, mut bots) = (0, 0);
    for seed in 1..40 {
        for (my_deck, bots_deck) in [("buggy_user", "rocks"), ("rocks", "buggy_user")] {
            let setup = optcg_play::session::GameSetup {
                mine: common::deck_file(my_deck),
                bots: common::deck_file(bots_deck),
                me: P0,
                first: First::Me,
                seed,
            };
            let mut s = Session::start(common::db(), &setup, common::STARTED).expect("starts");
            let mut rng = optcg_core::rng::Rng::new(seed);
            loop {
                let empty =
                    s.game().outcome().is_none() && s.game().decision().labels == ["Done choosing"];
                let actor = s.game().decision().actor;
                if empty && actor == P1 {
                    bots += 1;
                    assert!(!s.nothing_to_choose(), "seed {seed}: the bot's own");
                    assert!(!s.play_nothing_to_choose());
                }
                if empty && actor == P0 {
                    mine += 1;
                    assert!(s.nothing_to_choose(), "seed {seed}: mine");
                } else {
                    assert!(!s.nothing_to_choose(), "seed {seed}: {:?}", s.options());
                }
                if !common::step(&mut s, &mut rng) {
                    break;
                }
            }
        }
    }
    assert!(mine > 0, "an empty choice of mine came up");
    assert!(bots > 0, "an empty choice of the bot's came up");
}

/// OP09-056 Mr.3(Galdino): "[On Play] Look at 4 cards from the top of your deck; reveal up to 1
/// {Cross Guild} type card or card with a type including "Baroque Works" other than
/// [Mr.3(Galdino)] and add it to your hand." Three types, each named, and the name it excludes.
#[test]
fn a_search_names_every_type_it_takes() {
    let mut g = buggy()
        .hand(P0, &["OP09-056"])
        .deck(P0, &["OP09-051", FILLER, FILLER, FILLER, FILLER])
        .build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    act(&mut g, Action::Deploy(mr3));
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Mr. 3 (Galdino)'s effect, step 2 of 3: add up to 1 {Cross Guild}, {Former Baroque \
             Works} or {Baroque Works} type card other than [Mr. 3 (Galdino)] to your hand from \
             the cards you're looking at."
        )
    );
}

/// A step the board can't put in words falls back to "choose", keeps the engine's buttons and
/// shows the card's effect text. OP10-040's K.O. isn't in the typed data (the engine refuses
/// decks with it), so its step reads as a choice with nothing done to the card.
#[test]
fn a_step_it_cant_word_says_choose_and_shows_the_text() {
    let mut g = buggy()
        .hand(P0, &["OP10-040"])
        .rested_field(P1, &[FILLER])
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP10-040");
    act(
        &mut g,
        Action::Activate {
            card: event,
            choice: 0,
        },
    );
    let step = build_board(&g, P0, false).step.expect("a step line");
    let name = &g.db().def(g.card(event).card).name;
    assert_eq!(
        step.text,
        format!("{name}'s effect, step 2 of 2: choose up to 1 card.")
    );
    let text = g
        .db()
        .def(g.card(event).card)
        .text
        .clone()
        .expect("real text");
    assert_eq!(step.effect_text, Some(text.effect));
    assert_eq!(labels(&g), ["Done choosing", "Choose Mohji"]);
}
