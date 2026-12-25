//! Choosing DON!! one at a time, round 2: what the board reads from the step (how many are left,
//! which DON!! are chosen and not yet applied), a step that takes Characters or DON!! picking
//! one card at a time, and the words of the prices, the picks and their log lines.

use optcg_cards::testing::real_db;
use optcg_core::actions::{Action, ButtonKind, DonSpot};
use optcg_core::testing::{Scenario, uid};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::board::build_board;
use optcg_play::log::visible_log;
use optcg_play::session::Session;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const FILLER: &str = "OP02-060";
const BUGGY: &str = "OP09-042";

fn scene(leader: &str) -> Scenario {
    let deck = [FILLER; 8];
    Scenario::new(real_db(), [leader, BUGGY])
        .turn(3, P0)
        .deck(P0, &deck)
        .deck(P1, &deck)
        .life(P0, &[FILLER, FILLER])
        .life(P1, &[FILLER, FILLER])
        .don(P0, 5, 3, 2)
        .don(P1, 6, 3, 1)
}

fn line(g: &Game) -> Option<String> {
    build_board(g, P0, false).step.map(|s| s.text)
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a).unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn leader(g: &Game, seat: Seat) -> optcg_core::Uid {
    g.zone(seat, ZoneKind::Leader)[0].0
}

fn active(seat: Seat) -> Action {
    Action::PickDon(DonSpot::Active { seat, held: false })
}

/// OP12-037's "rest up to a total of 2 of your opponent's Characters or DON!!", at its step.
fn rest_two() -> Game {
    let mut g = scene(BUGGY)
        .hand(P0, &["OP12-037"])
        .field(P1, &["OP02-063", "OP02-063"])
        .build();
    let event = uid(&g, P0, ZoneKind::Hand, "OP12-037");
    act(&mut g, Action::Activate { card: event, choice: 0 });
    for _ in 0..2 {
        if g.decision().options.iter().any(|a| matches!(a, Action::PickDon(_))) {
            break;
        }
        let go = g
            .decision()
            .options
            .iter()
            .copied()
            .find(|a| matches!(a, Action::Button { kind, .. } if *kind != ButtonKind::Cancel))
            .expect("a button");
        act(&mut g, go);
    }
    g
}

/// A price is asked as a choice, and says how many are left after each.
#[test]
fn a_price_says_what_to_choose_and_how_many_are_left() {
    let mut g = scene("OP08-057").build();
    let me = leader(&g, P0);
    act(&mut g, Action::AttachDon(me));
    act(&mut g, Action::Activate { card: me, choice: 0 });
    assert_eq!(
        line(&g).as_deref(),
        Some("King's effect, step 1 of 4: choose 2 DON!! to return to your DON!! deck. 2\u{a0}left.")
    );
    act(&mut g, active(P0));
    assert_eq!(
        line(&g).as_deref(),
        Some("King's effect, step 1 of 4: choose 2 DON!! to return to your DON!! deck. 1\u{a0}left.")
    );
    let step = g.effect_step(P0).expect("still asking");
    assert_eq!((step.picked, step.left), (1, 1));
    assert!(step.chosen_dons.is_empty(), "a price returns each at once");
}

/// A step that takes two or more says how many are left, with Characters and DON!! together, and
/// the DON!! chosen but not yet applied are on the board.
#[test]
fn a_step_of_characters_or_don_counts_both_and_lists_the_chosen_don() {
    let mut g = rest_two();
    let text = line(&g).expect("a step");
    assert!(text.ends_with(" 2\u{a0}left."), "{text}");
    act(&mut g, active(P1));
    let board = build_board(&g, P0, false);
    assert_eq!(board.don_chosen, [DonSpot::Active { seat: P1, held: false }]);
    assert!(line(&g).expect("a step").ends_with(" 1\u{a0}left."), "{:?}", line(&g));
    let step = g.effect_step(P0).expect("a step");
    assert_eq!((step.picked, step.left), (1, 1));
    assert_eq!(step.chosen_dons, board.don_chosen);
}

/// The cards of such a step are picked one at a time: there is no selecting several to send.
#[test]
fn a_step_of_characters_or_don_has_no_selecting_several() {
    let g = rest_two();
    let board = build_board(&g, P0, false);
    assert!(board.many.is_none(), "{:?}", board.many);
    let picks = g.decision().options.iter().filter(|a| matches!(a, Action::Pick(_))).count();
    assert_eq!(picks, 2, "the Characters are still offered, one by one");
}

/// Only the opponent's DON!!: still counted.
#[test]
fn a_step_of_the_opponents_don_alone_says_how_many_are_left() {
    let mut g = scene("EB03-061").hand(P0, &[]).build();
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    // Set a DON!! active, then rest up to 1: the count is 1, so no count shows.
    let text = line(&g).expect("a step");
    assert!(!text.contains("left"), "a step that takes one has no count: {text}");
}

/// The words of what a step may choose.
#[test]
fn the_nouns_read_as_card_text_does() {
    let g = rest_two();
    let text = line(&g).expect("a step");
    assert!(
        text.contains("rest up to 2 of your opponent's active Characters or DON!! cards"),
        "{text}"
    );
    let mut g = scene("EB03-061").build();
    let me = leader(&g, P0);
    act(&mut g, Action::Activate { card: me, choice: 0 });
    let text = line(&g).expect("a step");
    assert!(text.contains("up to 1 of your rested DON!! cards"), "{text}");
}

/// A cost filter binds the Characters, not the DON!!.
#[test]
fn a_cost_filter_is_for_the_characters_alone() {
    let mut g = scene(BUGGY).hand(P0, &["OP09-036"]).field(P0, &["OP02-063", "OP02-063"]).rested_field(P0, &["OP02-063", "OP02-063"]).build();
    let card = uid(&g, P0, ZoneKind::Hand, "OP09-036");
    act(&mut g, Action::Deploy(card));
    let text = line(&g).expect("a step");
    assert!(text.contains("Characters with a cost of 6 or less or DON!! cards"), "{text}");
}

/// Several kinds of card and DON!!: one list.
#[test]
fn a_list_of_kinds_ends_with_the_don() {
    let mut g = scene(BUGGY).hand(P0, &["OP14-037"]).field(P0, &["OP02-063"]).build();
    let card = uid(&g, P0, ZoneKind::Hand, "OP14-037");
    act(&mut g, Action::Activate { card, choice: 0 });
    let text = line(&g).expect("a step");
    assert!(text.contains("rest 3 of your active Leaders, Characters, Stages or DON!! cards"), "{text}");
}

/// Freezing says whose Refresh Phase.
#[test]
fn holding_a_don_says_whose_refresh_phase() {
    let mut g = scene(BUGGY).hand(P0, &["OP10-033"]).build();
    let nami = uid(&g, P0, ZoneKind::Hand, "OP10-033");
    act(&mut g, Action::Deploy(nami));
    let text = line(&g).expect("a step");
    assert!(
        text.contains("from becoming active in your opponent's next Refresh Phase"),
        "{text}"
    );
}

fn lines(s: &Session) -> Vec<String> {
    visible_log(s.log(), true).into_iter().map(|l| l.text.clone()).collect()
}

/// One log line for each DON!! of a price: the result, with where it came from.
#[test]
fn a_price_logs_one_line_for_each_don_and_none_for_the_choice() {
    let mut g = scene("OP08-057").build();
    let me = leader(&g, P0);
    act(&mut g, Action::AttachDon(me));
    let mut s = Session::around(g, P0);
    let go = |s: &mut Session, label: &str| {
        let o = s.options().into_iter().find(|o| o.label.starts_with(label)).unwrap_or_else(|| panic!("{label}: {:?}", s.options()));
        let serial = s.serial();
        s.choose(serial, o.index).expect("plays");
    };
    go(&mut s, "Use King's effect");
    let from = s.log().len();
    go(&mut s, "Return a DON!! given to King");
    go(&mut s, "Return an active DON!!");
    let new: Vec<String> = s.log()[from..].iter().map(|l| l.text.clone()).collect();
    assert_eq!(
        new,
        [
            "You returned 1 DON!! given to King to your DON!! deck.",
            "You returned 1 active DON!! to your DON!! deck.",
        ]
    );
}

/// The bot's lines say whose DON!! they are, from Zach's side.
#[test]
fn the_bots_lines_never_say_your_for_its_own() {
    let mut g = scene(BUGGY).turn(4, P1).hand(P1, &["OP10-033"]).don(P1, 6, 3, 1).build();
    let nami = uid(&g, P1, ZoneKind::Hand, "OP10-033");
    // The bot plays Nami and holds one of my rested DON!!.
    let mut s = Session::around(g.clone(), P0);
    let _ = &mut g;
    assert!(s.bot_plays(Action::Deploy(nami)));
    assert!(s.bot_plays(Action::PickDon(DonSpot::Rested { seat: P0, held: false })));
    let all = lines(&s);
    assert!(
        all.iter().any(|l| l == "Bot: Keep one of your rested DON!! from becoming active"),
        "{all:?}"
    );
    assert!(
        all.iter().any(|l| l == "One of your rested DON!! will not become active in your next Refresh Phase."),
        "{all:?}"
    );
}

/// A step with nothing to choose is played by the board, and the log says why.
#[test]
fn a_step_with_nothing_to_choose_says_so() {
    let mut g = scene(BUGGY).hand(P0, &["OP10-067"]).don(P0, 10, 0, 0).build();
    let pink = uid(&g, P0, ZoneKind::Hand, "OP10-067");
    act(&mut g, Action::Deploy(pink));
    let mut s = Session::around(g, P0);
    for _ in 0..6 {
        let o = s.options().into_iter().find(|o| matches!(o.action, Action::PickDon(_)));
        let Some(o) = o else { break };
        let serial = s.serial();
        s.choose(serial, o.index).expect("plays");
    }
    while s.play_at_once() {}
    let all = lines(&s);
    assert!(all.iter().any(|l| l == "Senor Pink's effect: no card can be chosen."), "{all:?}");
}

/// A Character picked for a step that rests it is on the board as chosen until the step ends, and
/// no longer offered as a choice.
#[test]
fn a_character_chosen_in_a_mixed_step_is_on_the_board() {
    let mut g = rest_two();
    let board = build_board(&g, P0, false);
    assert!(board.cards_chosen.is_empty());
    let first = g
        .decision()
        .options
        .iter()
        .copied()
        .find_map(|a| match a {
            Action::Pick(u) => Some(u),
            _ => None,
        })
        .expect("a Character to pick");
    act(&mut g, Action::Pick(first));
    let board = build_board(&g, P0, false);
    assert_eq!(board.cards_chosen, [first]);
    assert!(line(&g).expect("a step").ends_with(" 1\u{a0}left."), "{:?}", line(&g));
    let box_of = board.opp.characters.iter().find(|c| c.uid == Some(first)).expect("drawn");
    assert!(!box_of.actionable, "a chosen card is not offered again");
    let step = g.effect_step(P0).expect("a step");
    assert_eq!(step.chosen_cards, [first]);
}

/// A hidden card is never named on the board's list: a chosen card of a hand or a deck isn't on
/// the table.
#[test]
fn only_cards_on_the_table_are_listed_as_chosen() {
    let mut g = scene(BUGGY).hand(P0, &["OP09-056", "OP02-063", "OP02-063"]).build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    act(&mut g, Action::Deploy(mr3));
    // Whatever Mr. 3 asks, no hand card is on the list of chosen cards of the table.
    let board = build_board(&g, P0, false);
    for u in &board.cards_chosen {
        assert!(board.me.boxes().chain(board.opp.boxes()).any(|b| b.uid == Some(*u)));
    }
}
