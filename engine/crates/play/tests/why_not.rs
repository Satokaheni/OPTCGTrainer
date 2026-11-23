//! `why_not_lines`: why a card on the screen can't do something right now.

use optcg_cards::testing::real_db;
use optcg_core::actions::Action;
use optcg_core::testing::{Scenario, uid, vanilla_db};
use optcg_core::{Game, Seat, ZoneKind};
use optcg_play::whynot::why_not_lines;

mod common;

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn base(turn: u32) -> Scenario {
    Scenario::new(vanilla_db(), ["L1", "L2"])
        .turn(turn, P0)
        .deck(P0, &["C1"; 3])
        .deck(P1, &["C1"; 3])
}

fn act(g: &mut Game, a: Action) {
    g.apply(&a)
        .unwrap_or_else(|e| panic!("{a:?} was refused: {e}"));
}

fn leader(g: &Game, seat: Seat) -> i32 {
    g.zone(seat, ZoneKind::Leader)[0].0
}

#[test]
fn why_not_sick_character() {
    let mut g = base(3).hand(P0, &["C1"]).don(P0, 5, 0, 5).build();
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    act(&mut g, Action::Deploy(c1));
    let lines = why_not_lines(&g, P0, c1, false);
    assert!(
        lines.iter().any(|l| l.contains("was played this turn")),
        "{lines:?}"
    );
    assert!(lines.contains(&"Attack: Char 1 was played this turn.".to_owned()));
}

#[test]
fn why_not_first_turn_attack() {
    let g = base(1).don(P0, 1, 0, 9).build();
    let lines = why_not_lines(&g, P0, leader(&g, P0), false);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("Neither player can battle on their first turn.")),
        "{lines:?}"
    );
}

#[test]
fn why_not_too_expensive() {
    let g = base(3).hand(P0, &["C5"]).don(P0, 2, 0, 8).build();
    let c5 = uid(&g, P0, ZoneKind::Hand, "C5");
    let lines = why_not_lines(&g, P0, c5, false);
    assert_eq!(
        lines,
        ["Play: Char 5 costs 5 DON!!, and you have 2 active."]
    );
}

#[test]
fn why_not_bot_deciding() {
    let g = base(3).hand(P0, &["C1"]).don(P0, 5, 0, 5).build();
    assert_eq!(g.decision().actor, P0);
    let lines = why_not_lines(&g, P1, leader(&g, P1), false);
    assert_eq!(lines, ["It is not your turn to decide."]);
}

#[test]
fn why_not_skips_what_is_offered() {
    let g = base(3).hand(P0, &["C1"]).don(P0, 5, 0, 5).build();
    let c1 = uid(&g, P0, ZoneKind::Hand, "C1");
    assert!(g.decision().options.contains(&Action::Deploy(c1)));
    assert_eq!(why_not_lines(&g, P0, c1, false), Vec::<String>::new());
}

#[test]
fn why_not_says_when_a_card_has_nothing_to_do() {
    let g = common::fresh_game(P0, 1);
    let (hand_uid, card) = g.zone(P0, ZoneKind::Hand)[0];
    let name = real_db().def(card).name.clone();
    assert_eq!(
        why_not_lines(&g, P0, hand_uid, false),
        [format!("Nothing to do with {name} right now.")]
    );
}

#[test]
fn why_not_gives_nothing_for_a_card_off_my_screen() {
    let g = common::fresh_game(P0, 1);
    let (opp_hand, _) = g.zone(P1, ZoneKind::Hand)[0];
    assert_eq!(why_not_lines(&g, P0, opp_hand, false), Vec::<String>::new());
    assert_eq!(why_not_lines(&g, P0, 424_242, false), Vec::<String>::new());
}

/// Review fix 3: a card on the tray counts as on the screen. Of the four cards Mr.3 looks at, two
/// can be taken; the other two get the engine's reason.
#[test]
fn why_not_explains_a_looked_at_card_that_cannot_be_chosen() {
    let filler = "OP02-060";
    let deck = [filler, "OP02-053", "OP16-056", "EB05-021", filler, filler];
    let mut g = Scenario::new(real_db(), ["OP09-042", "OP17-039"])
        .turn(3, P0)
        .hand(P0, &["OP09-056"])
        .deck(P0, &deck)
        .deck(P1, &[filler; 8])
        .don(P0, 10, 0, 0)
        .build();
    let mr3 = uid(&g, P0, ZoneKind::Hand, "OP09-056");
    let look: Vec<_> = g.zone(P0, ZoneKind::Deck)[..4]
        .iter()
        .map(|&(u, _)| u)
        .collect();
    act(&mut g, Action::Deploy(mr3));
    assert_eq!(g.shown_to(P0), look);

    let (vanilla, former_bw, other_mr3, alvida) = (look[0], look[1], look[2], look[3]);
    for offered in [former_bw, alvida] {
        assert!(g.decision().options.contains(&Action::Pick(offered)));
        assert_eq!(
            why_not_lines(&g, P0, offered, false),
            Vec::<String>::new(),
            "{offered}"
        );
    }
    for refused in [vanilla, other_mr3] {
        assert_eq!(
            why_not_lines(&g, P0, refused, false),
            ["Choose: That card can't be chosen for this effect."],
            "{refused}"
        );
    }
    assert_eq!(
        why_not_lines(&g, P1, vanilla, false),
        Vec::<String>::new(),
        "the other seat doesn't see the look"
    );
}

/// Selecting the card an effect resolves, when the table holds it nowhere else, never shows the
/// "Everything this card can do is offered above." of an empty answer: with no option naming it,
/// the lines say there is nothing to do with it.
#[test]
fn why_not_names_the_card_resolving() {
    use optcg_core::bot::RandomBot;
    use optcg_play::board::build_board;
    use optcg_play::options::my_options;

    let mut nothing_to_do = 0;
    for seed in 0..12 {
        let mut g = common::fresh_game(if seed % 2 == 0 { P0 } else { P1 }, seed);
        let mut bots = RandomBot::pair(seed);
        for _ in 0..1500 {
            if g.outcome().is_some() {
                break;
            }
            for me in Seat::BOTH {
                let board = build_board(&g, me, false);
                let Some(uid) = board.resolving.as_ref().and_then(|b| b.uid) else {
                    continue;
                };
                if board
                    .me
                    .boxes()
                    .chain(board.opp.boxes())
                    .any(|b| b.uid == Some(uid))
                    || my_options(&g, me).iter().any(|o| o.card == Some(uid))
                {
                    continue;
                }
                let lines = why_not_lines(&g, me, uid, false);
                assert!(
                    !lines.is_empty(),
                    "seed {seed}: no lines for the card resolving"
                );
                let name = &board.resolving.as_ref().expect("resolving").name;
                if lines == [format!("Nothing to do with {name} right now.")] {
                    nothing_to_do += 1;
                }
            }
            let actor = g.decision().actor;
            let pick = bots[actor.index()].choose(&g.view(actor), &g.decision().options);
            let action = g.decision().options[pick];
            g.apply(&action).expect("an offered option is accepted");
        }
    }
    assert!(nothing_to_do > 0, "some game resolved a card off the table");
}

/// With show-everything on, a card of the bot's hand is on the screen, so selecting it says there
/// is nothing to do with it. With it off, that card is off the screen and gets no lines.
#[test]
fn why_not_names_the_bots_hand_card_with_show_everything() {
    let g = common::fresh_game(P0, 1);
    let (opp_hand, card) = g.zone(P1, ZoneKind::Hand)[0];
    let name = real_db().def(card).name.clone();
    assert_eq!(
        why_not_lines(&g, P0, opp_hand, true),
        [format!("Nothing to do with {name} right now.")]
    );
    assert_eq!(why_not_lines(&g, P0, opp_hand, false), Vec::<String>::new());
}
