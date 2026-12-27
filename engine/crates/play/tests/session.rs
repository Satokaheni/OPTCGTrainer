//! The test-game session: Zach's moves, the bot's moves, the log and the flags.

mod common;

use optcg_core::bot::first_player;
use optcg_core::rng::Rng;
use optcg_core::{Phase, Seat};
use optcg_play::decks::DeckFile;
use optcg_play::log::{LogKind, LogLine, collapse_repeats, counted, simple_log, visible_log};
use optcg_play::session::{AtOnce, ChooseError, First, Session, StartError, Waiting};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn over_text(s: &Session) -> String {
    match s.waiting() {
        Waiting::Over(text) => text,
        other => panic!("the game isn't over: {other:?}"),
    }
}

#[test]
fn a_whole_game_plays_out() {
    let mut s = common::start(P0, First::Me, 11);
    let mut rng = Rng::new(5);
    common::play_to_end(&mut s, &mut rng, 1_500);

    let text = over_text(&s);
    assert!(
        ["You won: ", "You lost: ", "Draw: "]
            .iter()
            .any(|p| text.starts_with(p)),
        "{text}"
    );
    assert_eq!(s.playtest().result.as_deref(), Some(text.as_str()));
    let last = s.log().last().expect("a played game has a log");
    assert_eq!(last.kind, LogKind::Result);
    assert_eq!(last.text, text);
    assert_eq!(s.serial(), s.playtest().saved.choices.len() as u64);
    assert!(
        s.log().iter().all(|l| !l.text.starts_with("Waiting for")),
        "the status line shows the phase, so the log skips phase changes"
    );
    assert_eq!(
        s.playtest().log,
        s.log().iter().map(|l| l.text.clone()).collect::<Vec<_>>(),
        "the file keeps every line's text"
    );
    let replayed = s
        .playtest()
        .saved
        .replay(common::db())
        .expect("the record replays");
    assert_eq!(replayed.outcome(), s.game().outcome());
    assert!(s.options().is_empty(), "a finished game offers nothing");
}

#[test]
fn my_move_is_logged_before_its_events() {
    let mut s = common::start(P0, First::Me, 3);
    assert!(s.log().is_empty());
    s.choose(0, 0).expect("keep the hand");
    let log = s.log();
    assert_eq!(log[0].kind, LogKind::MyChoice);
    assert_eq!(log[0].text, "You: Keep this hand");
    assert!(log[1..].iter().all(|l| l.kind == LogKind::Event));
}

#[test]
fn stale_choice_is_ignored() {
    let mut s = common::start(P0, First::Me, 11);
    let mut rng = Rng::new(1);
    for _ in 0..5 {
        common::step(&mut s, &mut rng);
    }
    while s.waiting() != Waiting::Me {
        assert!(
            common::step(&mut s, &mut rng),
            "the game ended before my next decision"
        );
    }
    let (serial, board, log) = (s.serial(), s.board(true), s.log().to_vec());
    assert!(serial > 0);
    for got in [serial + 1, serial.wrapping_sub(1)] {
        match s.choose(got, 0) {
            Err(ChooseError::Stale { now, got: g }) => assert_eq!((now, g), (serial, got)),
            other => panic!("expected Stale, got {other:?}"),
        }
    }
    assert_eq!(s.serial(), serial);
    assert_eq!(s.board(true), board);
    assert_eq!(s.log(), log.as_slice());
}

#[test]
fn a_choice_out_of_range_changes_nothing() {
    let mut s = common::start(P0, First::Me, 11);
    let n = s.options().len();
    let board = s.board(true);
    assert!(matches!(s.choose(0, n), Err(ChooseError::NoSuchOption(i)) if i == n));
    assert!(
        matches!(s.choose(9, n), Err(ChooseError::Stale { .. })),
        "a stale click is refused before its index is looked at"
    );
    assert_eq!((s.serial(), s.board(true)), (0, board));
    assert!(s.log().is_empty());
}

#[test]
fn choose_refuses_when_the_bot_decides() {
    let mut s = common::start(P0, First::Bot, 11);
    assert_eq!(s.waiting(), Waiting::Bot);
    assert!(s.options().is_empty(), "the bot's options are not mine");
    assert!(matches!(
        s.choose(s.serial(), 0),
        Err(ChooseError::NotMyDecision)
    ));
    assert!(!s.choose_only());
    assert_eq!(s.serial(), 0);
}

#[test]
fn only_choice_is_false_while_the_bot_decides() {
    let mut lone_bot_decisions = 0;
    let mut lone_my_decisions = 0;
    for seed in 1..=10 {
        let mut s = common::start(P0, First::Me, seed);
        let mut rng = Rng::new(seed);
        loop {
            let lone = s.game().decision().options.len() == 1;
            match s.waiting() {
                Waiting::Bot => {
                    assert!(
                        !s.only_choice(),
                        "seed {seed}: the bot's option count is hidden"
                    );
                    lone_bot_decisions += usize::from(lone);
                }
                Waiting::Me => {
                    assert_eq!(s.only_choice(), lone);
                    lone_my_decisions += usize::from(lone);
                }
                Waiting::Over(_) => assert!(!s.only_choice()),
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
        }
    }
    assert!(
        lone_bot_decisions > 0,
        "a bot decision with one option was met"
    );
    assert!(
        lone_my_decisions > 0,
        "a decision of mine with one option was met"
    );
}

#[test]
fn bot_choice_lines_only_with_show_all() {
    let mut s = common::start(P0, First::Bot, 11);
    assert!(s.bot_move());
    assert!(s.log().iter().any(|l| l.kind == LogKind::BotChoice));

    let mut rng = Rng::new(11);
    common::play_to_end(&mut s, &mut rng, 1_500);
    let log = s.log();
    let bot_lines = log.iter().filter(|l| l.kind == LogKind::BotChoice).count();
    assert!(bot_lines > 10, "a whole game has many bot moves");
    for line in log {
        assert_eq!(
            line.text.starts_with("Bot: "),
            line.kind == LogKind::BotChoice,
            "{line:?}"
        );
    }
    let shown = visible_log(log, false);
    assert!(shown.iter().all(|l| !l.text.starts_with("Bot: ")));
    assert_eq!(shown.len(), log.len() - bot_lines);
    assert_eq!(visible_log(log, true).len(), log.len());
}

#[test]
fn bot_stops_when_the_game_ends() {
    let mut ended_on_bot_move = false;
    for seed in 1..=40 {
        let mut s = common::start(P0, First::Me, seed);
        let mut rng = Rng::new(seed);
        let mut bot_moved_last = false;
        loop {
            let bot_decides = s.waiting() == Waiting::Bot;
            if !common::step(&mut s, &mut rng) {
                break;
            }
            bot_moved_last = bot_decides;
            assert!(s.serial() <= 1_500);
        }
        let (serial, lines) = (s.serial(), s.log().len());
        assert!(!s.bot_move());
        assert!(matches!(
            s.choose(serial, 0),
            Err(ChooseError::NotMyDecision)
        ));
        assert!(!s.choose_only());
        assert_eq!((s.serial(), s.log().len()), (serial, lines));
        ended_on_bot_move |= bot_moved_last;
    }
    assert!(ended_on_bot_move, "one of 40 games ends on the bot's move");
}

fn in_counter_step(s: &Session) -> bool {
    let board = s.board(false);
    board.my_decision && board.phase == Phase::Counter
}

#[test]
fn concede_mid_prompt_finishes_the_file() {
    let mut found = false;
    for seed in 1..=60 {
        let mut s = common::start(P0, First::Me, seed);
        let mut rng = Rng::new(seed);
        while !in_counter_step(&s) {
            if !common::step(&mut s, &mut rng) {
                break;
            }
        }
        if !in_counter_step(&s) {
            continue;
        }
        found = true;
        let serial = s.serial();
        s.concede();
        let text = over_text(&s);
        assert!(text.starts_with("You lost"), "{text}");
        assert_eq!(s.playtest().result.as_deref(), Some(text.as_str()));
        assert_eq!(s.log().last().map(|l| l.kind), Some(LogKind::Result));
        assert!(!s.bot_move());
        assert!(matches!(
            s.choose(serial, 0),
            Err(ChooseError::NotMyDecision)
        ));
        assert!(s.options().is_empty());
        assert_eq!(s.serial(), serial, "a concession is not a recorded move");
        let lines = s.log().len();
        s.concede();
        assert_eq!(s.log().len(), lines, "conceding twice changes nothing");
        break;
    }
    assert!(found, "some game reaches my Counter step within 60 seeds");
}

#[test]
fn coin_flip_matches_first_player() {
    for me in [P0, P1] {
        let s = common::start(me, First::CoinFlip, 7);
        assert_eq!(s.game().decision().actor, first_player(7));
        let expected = if first_player(7) == me {
            Waiting::Me
        } else {
            Waiting::Bot
        };
        assert_eq!(s.waiting(), expected);
    }
}

#[test]
fn first_me_and_first_bot_choose_who_decides() {
    for me in [P0, P1] {
        assert_eq!(common::start(me, First::Me, 2).game().decision().actor, me);
        assert_eq!(
            common::start(me, First::Bot, 2).game().decision().actor,
            me.other()
        );
    }
}

#[test]
fn my_deck_goes_to_my_seat() {
    let s = common::start(P1, First::Me, 2);
    let saved = &s.playtest().saved;
    assert_eq!(saved.decks[P1.index()], common::deck_file("rocks").text);
    assert_eq!(
        saved.decks[P0.index()],
        common::deck_file("buggy_user").text
    );
    assert_eq!(s.playtest().me, P1);
    assert_eq!(
        s.playtest().deck_names,
        ["rocks".to_owned(), "buggy_user".to_owned()]
    );
    assert_eq!(s.playtest().started_unix, common::STARTED);
    assert_eq!(s.playtest().format, 1);
}

#[test]
fn flag_records_the_decision() {
    let mut s = common::start(P0, First::Me, 11);
    let mut rng = Rng::new(2);
    for _ in 0..4 {
        common::step(&mut s, &mut rng);
    }
    let n = s.serial();
    assert_eq!(s.flag("x"), 1);
    let flag = &s.playtest().flags[0];
    assert_eq!((flag.decision, flag.note.as_str()), (n as usize, "x"));
    assert_eq!(flag.turn, s.board(false).turn);
    assert_eq!(s.flag("y"), 2);
    let line = &s.log()[s.log().len() - 2];
    assert_eq!(line.kind, LogKind::Flag);
    assert_eq!(line.text, format!("Flag 1 saved at move {n}."));
    assert_eq!(s.serial(), n, "a flag is not a move");
    assert_eq!(s.playtest().log.last(), s.log().last().map(|l| &l.text));
}

#[test]
fn my_only_choice_plays_itself() {
    let mut found = false;
    'seeds: for seed in 1..=20 {
        let mut s = common::start(P0, First::Me, seed);
        let mut rng = Rng::new(seed);
        loop {
            if s.waiting() == Waiting::Me && !s.only_choice() {
                let before = (s.serial(), s.log().len());
                assert!(!s.choose_only(), "more than one option is a real choice");
                assert_eq!((s.serial(), s.log().len()), before);
            }
            if s.waiting() == Waiting::Me && s.only_choice() {
                let before = s.serial();
                assert!(s.choose_only());
                assert_eq!(s.serial(), before + 1);
                let line = s
                    .log()
                    .iter()
                    .rev()
                    .find(|l| l.kind == LogKind::MyChoice)
                    .expect("my line");
                assert!(line.text.starts_with("You: "), "{}", line.text);
                assert!(line.text.ends_with("(only choice)"), "{}", line.text);
                found = true;
                break 'seeds;
            }
            if !common::step(&mut s, &mut rng) {
                break;
            }
        }
    }
    assert!(found, "a lone option of mine comes up within 20 games");
}

/// Ruling R37: over random games of both decks on both sides, every decision of mine whose only
/// option is "Don't block" is played for me at once, as a recorded move with a line saying why.
/// The bot's lone "Don't block" is its own, and a block step of mine with a Blocker still asks.
#[test]
fn a_lone_dont_block_is_played_for_me() {
    let (mut mine, mut bots, mut asked) = (0, 0, 0);
    for seed in 1..30 {
        for (my_deck, bots_deck) in [("buggy_user", "rocks"), ("rocks", "buggy_user")] {
            let setup = optcg_play::session::GameSetup {
                mine: common::deck_file(my_deck),
                bots: common::deck_file(bots_deck),
                me: P0,
                first: First::Me,
                seed,
            };
            let mut s = Session::start(common::db(), &setup, common::STARTED).expect("starts");
            let mut rng = Rng::new(seed);
            loop {
                let at = format!("seed {seed} move {}", s.serial());
                let g = s.game();
                let open = g.outcome().is_none();
                let lone = open && g.decision().labels == ["Don't block"];
                let labels = &g.decision().labels;
                let block_step =
                    open && labels.len() > 1 && labels.contains(&"Don't block".to_owned());
                let actor = g.decision().actor;
                if lone && actor == P1 {
                    bots += 1;
                    assert_eq!(s.at_once(), None, "{at}: the bot's own");
                    assert!(!s.play_at_once(), "{at}: the bot's own");
                } else if lone {
                    mine += 1;
                    assert_eq!(s.at_once(), Some(AtOnce::NoBlocker), "{at}");
                    let (serial, lines) = (s.serial(), s.log().len());
                    assert!(s.play_at_once(), "{at}: played for me");
                    assert_eq!(s.serial(), serial + 1, "{at}: a normal recorded move");
                    let said: Vec<&str> =
                        s.log()[lines..].iter().map(|l| l.text.as_str()).collect();
                    assert_eq!(
                        said.first(),
                        Some(&"You have no Blocker that can block."),
                        "{at}: {said:?}"
                    );
                    continue;
                } else if block_step && actor == P0 {
                    asked += 1;
                    assert_eq!(s.at_once(), None, "{at}: a Blocker can block");
                }
                if !common::step(&mut s, &mut rng) {
                    break;
                }
            }
        }
    }
    assert!(mine > 0, "a lone \"Don't block\" of mine came up");
    assert!(bots > 0, "a lone \"Don't block\" of the bot's came up");
    assert!(asked > 0, "a block step of mine with a Blocker came up");
}

/// Ruling R37's line comes back on resume, in place of the old "You: Don't block".
#[test]
fn a_lone_dont_block_line_comes_back_on_resume() {
    let mut s = common::start(P0, First::Bot, 3);
    let mut rng = Rng::new(3);
    loop {
        if s.at_once() == Some(AtOnce::NoBlocker) {
            assert!(s.play_at_once());
            break;
        }
        assert!(
            common::step(&mut s, &mut rng),
            "a lone \"Don't block\" of mine came up"
        );
    }
    let resumed = Session::resume(common::db(), s.playtest().clone()).expect("resumes");
    let texts = |s: &Session| s.log().iter().map(|l| l.text.clone()).collect::<Vec<_>>();
    assert_eq!(texts(&resumed), texts(&s));
}

#[test]
fn start_refuses_a_deck_the_engine_cannot_play() {
    let mut setup = common::setup(P0, First::Me, 1);
    let luffy =
        std::fs::read_to_string(optcg_cards::repo_path("decks/luffy_rg.txt")).expect("deck");
    setup.bots = DeckFile {
        name: "luffy_rg".to_owned(),
        text: luffy,
    };
    match Session::start(common::db(), &setup, common::STARTED) {
        Err(StartError::Unsupported { name, refused }) => {
            assert_eq!(name, "luffy_rg");
            assert_eq!(refused.cards.len(), 16);
        }
        other => panic!("expected Unsupported, got {:?}", other.map(|_| ())),
    }
    setup.bots.text = "garbage".to_owned();
    match Session::start(common::db(), &setup, common::STARTED) {
        Err(StartError::Deck { name, .. }) => assert_eq!(name, "luffy_rg"),
        other => panic!("expected Deck, got {:?}", other.map(|_| ())),
    }
}

/// Ruling R14: the simple log keeps what Zach asked for (mulligans, what a search showed and
/// took, the battles) and drops the bookkeeping.
#[test]
fn simple_log_keeps_mulligans_searches_and_battles() {
    let mut s = common::start(P0, First::Me, 11);
    let mut rng = Rng::new(5);
    common::play_to_end(&mut s, &mut rng, 1_500);
    let full = visible_log(s.log(), false);
    let simple = simple_log(full.clone());
    let texts: Vec<&str> = simple.iter().map(|l| l.text.as_str()).collect();

    let mulligans = texts
        .iter()
        .filter(|t| t.ends_with(" opening hand."))
        .count();
    assert_eq!(mulligans, 2, "both mulligan lines: {texts:#?}");
    let revealed: Vec<&str> = full
        .iter()
        .map(|l| l.text.as_str())
        .filter(|t| t.contains(" revealed "))
        .collect();
    assert!(!revealed.is_empty(), "the game reveals cards");
    assert!(
        revealed.iter().all(|r| texts.contains(r)),
        "every revealed line stays"
    );
    assert!(
        texts.iter().any(|t| t.contains(" attacked ")),
        "an attack stays"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.contains(" from the deck to the hand.")),
        "what a search took stays"
    );
    for t in &texts {
        assert!(!t.contains(" drew "), "no draws: {t}");
        assert!(!t.contains("DON!!"), "no DON!! lines: {t}");
        assert!(!t.ends_with("'s effect ended."), "no effect ends: {t}");
        assert!(!t.starts_with("You: "), "no choice lines: {t}");
    }
    assert!(simple.len() < full.len(), "the simple log is shorter");
}

/// R14: each play shows once in the simple log. A Character or Stage is played with no "moved"
/// line at all, and an Event used from the hand keeps its reveal and its effect line but not the
/// "moved it from the hand to the trash" line after them.
#[test]
fn each_play_shows_once_in_the_simple_log() {
    let mut s = common::start(P0, First::Me, 11);
    let mut rng = Rng::new(5);
    common::play_to_end(&mut s, &mut rng, 1_500);
    let full = visible_log(s.log(), true);
    let simple = simple_log(full.clone());
    assert!(simple.iter().any(|l| l.text.contains(" played ")));
    for line in &full {
        assert!(
            !line.text.contains("from the hand to the Character area")
                && !line.text.contains("from the hand to the Stage area"),
            "the engine writes no move line for a play: {}",
            line.text
        );
    }
    let mut doubles = Vec::new();
    // An Event used from the hand: "X revealed C.", "C's effect began.", then (a cost line
    // or two later) "X moved C from the hand to the trash." A Character's effect that trashes
    // another copy of itself has no reveal, and its line stays.
    for (i, line) in full.iter().enumerate() {
        let Some(card) = line
            .text
            .split(" revealed ")
            .nth(1)
            .and_then(|c| c.strip_suffix('.'))
        else {
            continue;
        };
        if full.get(i + 1).map(|l| l.text.as_str()) != Some(&format!("{card}'s effect began.")) {
            continue;
        }
        let moved = format!(" moved {card} from the hand to the trash.");
        if let Some(next) = full[i + 2..]
            .iter()
            .take(3)
            .find(|l| l.text.ends_with(&moved))
        {
            doubles.push(*next);
        }
    }
    assert!(!doubles.is_empty(), "the game uses an Event from the hand");
    for double in doubles {
        assert!(
            !simple.iter().any(|l| std::ptr::eq(*l, double)),
            "shown twice: {}",
            double.text
        );
    }
}

/// The simple log shows a run of identical lines once, with its count; the stored log keeps
/// every line.
#[test]
fn simple_log_collapses_repeats() {
    let line = |text: &str| LogLine {
        text: text.to_owned(),
        kind: LogKind::Event,
        key: true,
        opens: false,
        hidden: None,
    };
    let log = [line("A."), line("B."), line("B."), line("B."), line("A.")];
    let shown: Vec<String> = collapse_repeats(log.iter().collect())
        .into_iter()
        .map(|(l, n)| counted(l, n))
        .collect();
    assert_eq!(shown, ["A.", "B. (×3)", "A."]);
    assert_eq!(log.len(), 5);

    let mut s = common::start(P0, First::Me, 11);
    let mut rng = Rng::new(5);
    common::play_to_end(&mut s, &mut rng, 1_500);
    let simple = simple_log(visible_log(s.log(), false));
    let collapsed = collapse_repeats(simple.clone());
    assert!(collapsed.len() < simple.len(), "a whole game has repeats");
    assert_eq!(
        collapsed.iter().map(|&(_, n)| n).sum::<usize>(),
        simple.len(),
        "every line is counted"
    );
    assert!(collapsed.windows(2).all(|w| w[0].0.text != w[1].0.text));
}

/// The saved playtest files, where this checkout has them (they aren't tracked), still resume to
/// their saved move count.
#[test]
fn every_saved_playtest_resumes_to_its_move_count() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../playtests");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
        if path.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let file = optcg_play::playtest::Playtest::load(&path).expect("the file loads");
        let moves = file.saved.choices.len() as u64;
        let s = Session::resume(common::db(), file)
            .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
        assert_eq!(s.serial(), moves, "{}", path.display());
    }
}
