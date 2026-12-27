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
            "Miss Buckingham Stussy's effect: stop up to 1 of your opponent's Characters with a \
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
            "Mr.3(Galdino)'s effect, step 2 of 3: add up to 1 {Cross Guild}, {Former Baroque \
             Works} or {Baroque Works} type card other than [Mr.3(Galdino)] to your hand from \
             the cards you're looking at."
        )
    );
}

/// OP14-104 Gecko Moria: "[On Play] Select up to 1 {Thriller Bark Pirates} type Character with a cost
/// of 4 or less from your trash and play it or add it to the top of your Life cards face-up." The
/// pick comes after a step that only checks the look found something, and the cards it picks from lie
/// in the trash: the question says so, not "the cards you're looking at".
#[test]
fn a_pick_from_a_look_at_the_trash_says_from_your_trash() {
    let mut g = Scenario::new(optcg_cards::testing::set_db("1.46b"), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
        .hand(P0, &["OP14-104"])
        .trash(P0, &["OP06-082"])
        .build();
    let moria = uid(&g, P0, ZoneKind::Hand, "OP14-104");
    act(&mut g, Action::Deploy(moria));
    let said = line(&g).expect("a question");
    assert!(said.contains("from your trash") && !said.contains("looking at"), "{said}");
}

/// A step the board can't put in words falls back to "choose" and shows the card's effect text.
/// No card the engine plays has one (`step::listed`), so the step is made: a target with a type
/// no set names.
#[test]
fn a_step_it_cant_word_says_choose_and_shows_the_text() {
    use optcg_cards::v3::{Effect, Target};
    use optcg_core::effects::EffectStep;
    let target = Target { target_count: 1, deployed_character: true, only_categories: vec![60000], ..Target::default() };
    let step = EffectStep {
        effect: Effect { trash_card: true, ..Effect::default() },
        target,
        target_overrides: Vec::new(),
        exact: false,
        make_room: false,
        number: 1,
        steps: 1,
        picked: 0,
        left: 1,
        chosen_dons: Vec::new(),
        chosen_cards: Vec::new(),
        next_turn: false,
    };
    let line = optcg_play::step::question(&common::db(), &step, "X's effect", "Trash a Character.", None);
    assert_eq!(line.text, "X's effect: choose up to 1 card.");
    assert_eq!(line.effect_text.as_deref(), Some("Trash a Character."));
}

/// OP10-067 Senor Pink looks at the trash and takes a purple Event with a cost of 5 or less. The step
/// itself only says "1 card of the trash"; what may be taken stands in the step before, and the
/// question says it.
#[test]
fn a_pick_from_the_trash_says_so_and_keeps_the_cards_text() {
    let mut g = buggy().hand(P0, &["OP10-067"]).trash(P0, &["EB01-038", FILLER]).build();
    let card = uid(&g, P0, ZoneKind::Hand, "OP10-067");
    act(&mut g, Action::Deploy(card));
    for _ in 0..6 {
        if line(&g).is_some_and(|l| l.contains("step 3")) {
            break;
        }
        let next = *g.decision().options.iter().rfind(|a| !matches!(a, Action::Pick(_))).unwrap_or(&g.decision().options[0]);
        act(&mut g, next);
    }
    let step = build_board(&g, P0, false).step.expect("a step line");
    assert_eq!(step.text, "Senor Pink's effect, step 3 of 5: add up to 1 purple Event card with a cost of 5 or less to your hand from your trash.");
    let text = g.db().def(g.card(card).card).text.clone().expect("real text");
    assert_eq!(step.effect_text, Some(text.effect), "what may be taken stands only in the text");
}

/// OP07-009 Dogura & Magura: "Up to 1 of your red Characters with a cost of 1 gains [Double Attack]
/// during this turn."
#[test]
fn a_gained_double_attack_is_worded() {
    let mut g = buggy().hand(P0, &["OP07-009"]).field(P0, &["OP02-015"]).build();
    let card = uid(&g, P0, ZoneKind::Hand, "OP07-009");
    act(&mut g, Action::Deploy(card));
    assert_eq!(
        line(&g).as_deref(),
        Some("Dogura & Magura's effect: give up to 1 of your red Characters with a cost of 1 or less [Double Attack].")
    );
    assert_eq!(labels(&g), ["Done choosing", "Give Makino [Double Attack]"]);
}

fn teach_game() -> Scenario {
    Scenario::new(real_db(), ["OP09-081", "OP17-039"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 10, 0, 0)
}

/// OP09-089 Stronger: "... Then, give up to 1 of your opponent's Characters –2 cost during this
/// turn." The step is worded as card text words it, with the sign printed.
#[test]
fn a_cost_change_is_worded() {
    let mut g = teach_game()
        .field(P0, &["OP09-089"])
        .hand(P0, &[FILLER])
        .field(P1, &[FILLER])
        .build();
    let (stronger, pay) = (
        uid(&g, P0, ZoneKind::Characters, "OP09-089"),
        uid(&g, P0, ZoneKind::Hand, FILLER),
    );
    act(&mut g, Action::Activate { card: stronger, choice: 0 });
    act(&mut g, Action::Pick(pay));
    assert_eq!(
        line(&g).as_deref(),
        Some("Stronger's effect, step 3 of 3: give up to 1 of your opponent's Characters \u{2212}2 cost.")
    );
    assert_eq!(labels(&g), ["Done choosing", "Give Mohji \u{2212}2 cost"]);
}

/// OP09-093 Marshall.D.Teach's second step negates a Character and stops it attacking: one
/// choice, worded as one.
#[test]
fn a_negation_that_also_stops_attacks_is_worded_as_one() {
    let mut g = teach_game()
        .hand(P0, &["OP09-093"])
        .field(P1, &[FILLER])
        .build();
    let teach = uid(&g, P0, ZoneKind::Hand, "OP09-093");
    act(&mut g, Action::Deploy(teach));
    act(&mut g, Action::Activate { card: teach, choice: 1 });
    let leader = leader(&g, P1);
    act(&mut g, Action::Pick(leader));
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Marshall.D.Teach's effect, step 2 of 2: negate the effects of up to 1 of your \
             opponent's Characters and stop it from attacking."
        )
    );
    assert_eq!(
        labels(&g),
        ["Done choosing", "Negate Mohji's effects and stop it from attacking"]
    );
}

/// OP09-097 Black Vortex's [Counter]: "Negate the effect of up to 1 of your opponent's Leader or
/// Character cards and give that card −4000 power during this turn." Two things in one choice.
#[test]
fn a_negation_that_also_takes_power_is_worded_as_one() {
    let mut g = teach_game().turn(4, P1).hand(P0, &["OP09-097"]).field(P1, &[FILLER]).build();
    let vortex = uid(&g, P0, ZoneKind::Hand, "OP09-097");
    let (mine, theirs) = (leader(&g, P0), leader(&g, P1));
    act(&mut g, Action::Attack(theirs));
    act(&mut g, Action::Pick(mine));
    for _ in 0..4 {
        if g.decision().options.contains(&Action::Pick(vortex)) {
            break;
        }
        let pass = g.decision().options[0];
        act(&mut g, pass);
    }
    act(&mut g, Action::Pick(vortex));
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Black Vortex's effect, step 2 of 2: negate the effects of up to 1 of your opponent's \
             Leader or Characters and give it \u{2212}4000 power."
        )
    );
    assert!(
        labels(&g).contains(&"Negate Mohji's effects and give it \u{2212}4000 power".to_owned()),
        "{:?}",
        labels(&g)
    );
}

/// OP09-084 Catarina Devon asks which keyword she gains, in plain words.
#[test]
fn catarinas_three_choices_are_worded() {
    let mut g = teach_game().field(P0, &["OP09-084"]).build();
    let catarina = uid(&g, P0, ZoneKind::Characters, "OP09-084");
    act(&mut g, Action::Activate { card: catarina, choice: 0 });
    assert_eq!(
        labels(&g),
        ["Gain [Double Attack]", "Gain [Banish]", "Gain [Blocker]"]
    );
}

/// PRB02-015 Shiryu's [On K.O.] K.O.s a Character, worded as card text words it: the verb on the
/// button is "K.O.", and the prompt says whose Characters and what cost they may have.
#[test]
fn a_ko_is_worded() {
    use optcg_core::actions::ButtonKind;
    let mut g = teach_game()
        .turn(4, P1)
        .rested_field(P0, &["PRB02-015"])
        .field(P1, &["OP01-065", FILLER])
        .build();
    let (vergo, shiryu) = (
        uid(&g, P1, ZoneKind::Characters, "OP01-065"),
        uid(&g, P0, ZoneKind::Characters, "PRB02-015"),
    );
    act(&mut g, Action::Attack(vergo));
    act(&mut g, Action::Pick(shiryu));
    act(&mut g, Action::Button { kind: ButtonKind::NoBlocker, choice: -1 });
    act(&mut g, Action::Button { kind: ButtonKind::ResolveAttack, choice: -1 });
    assert_eq!(
        line(&g).as_deref(),
        Some(
            "Shiryu's effect: K.O. up to 1 of your opponent's Characters with a base cost of 4 or less."
        )
    );
    assert_eq!(labels(&g), ["Done choosing", "K.O. Mohji"]);
}

// ---------------------------------------------------------------------------------------------
// Fix round 3: the settings the cards that follow their print added, in the words

/// A game on the sim's 1.46b cards (the by-text lines apply there) where P0's Leader is `leader`.
fn print_game(leader: &str) -> Scenario {
    Scenario::new(optcg_cards::testing::set_db("1.46b"), [leader, "OP17-039"])
        .turn(3, P0)
        .deck(P0, &[FILLER; 8])
        .deck(P1, &[FILLER; 8])
        .don(P0, 6, 4, 0)
}

/// ST38-001 Mr.0(Crocodile), print (`data/card_text_1.46b.jsonl`): "[Activate: Main] [Once Per Turn] You may K.O. 1 of your
/// Characters with a type including "Baroque Works" and a base cost of 3 or more: Draw 1 card." The question's own words
/// are a paraphrase of that ("1 of your {Baroque Works} or {Former Baroque Works} type Characters ..."); the bound the
/// data lacks and the engine enforces ("a base cost of 3 or more") is in them, as the print has it.
#[test]
fn st38_001_says_the_base_cost_it_asks_for() {
    let mut g = print_game("ST38-001").field(P0, &["OP02-063", FILLER]).build();
    let l = leader(&g, P0);
    act(&mut g, Action::Activate { card: l, choice: 1 });
    let text = line(&g).expect("a question");
    assert!(
        text.contains("Characters with a base cost of 3 or more."),
        "{text}"
    );
}

/// P-136 Usopp, print: "Give up to 1 rested DON!! card to your {Straw Hat Crew} type Leader or 1 of your Characters."
/// The type is the Leader's: the words must not put it on the Characters, which any Character of yours may take.
#[test]
fn p_136_says_the_type_is_the_leaders() {
    let mut g = print_game("OP01-001").field(P0, &["P-136", FILLER]).build();
    let u = uid(&g, P0, ZoneKind::Characters, "P-136");
    act(&mut g, Action::Activate { card: u, choice: 0 });
    let text = line(&g).expect("a question");
    assert!(
        text.contains("{Straw Hat Crew} type Leader or your Characters"),
        "{text}"
    );
}
