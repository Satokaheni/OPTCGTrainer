//! What the log writes for cards the 1,200 recorded games of 2026-12-20 showed the engine's
//! reveal tracker counting differently from the sim's.

use optcg_cards::testing::set_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Seat, ZoneKind};
use optcg_simfmt::log::{LogMemory, log_lines_tracked};

const F: &str = "OP02-060";
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

fn fields(l: &str) -> Vec<&str> {
    l.split('|').collect()
}

/// The numbered move records of `lines` as owner, card, from and to.
fn moves(lines: &[String]) -> Vec<[String; 4]> {
    lines
        .iter()
        .map(|l| fields(l))
        .filter(|f| f.len() >= 13 && !f[1].is_empty() && f[1].bytes().all(|b| b.is_ascii_digit()))
        .map(|f| [f[2], f[3], f[4], f[6]].map(str::to_owned))
        .collect()
}

/// P0 hits P1's Life card `id` with the Leader and activates its [Trigger], answering every
/// question with the first target. Returns every line the moves wrote.
fn use_trigger(id: &str) -> Vec<String> {
    let mut g = Scenario::new(set_db("1.46b"), ["OP09-042", "OP17-039"])
        .turn(6, P0)
        .deck(P0, &[F; 10])
        .deck(P1, &[F; 10])
        .life(P0, &[F; 3])
        .life(P1, &[id, F, F])
        .field(P0, &[F])
        .don(P0, 10, 0, 0)
        .don(P1, 5, 0, 5)
        .build();
    let leader = g.zone(P0, ZoneKind::Leader)[0].0;
    let mut memory = LogMemory::new(&g);
    let mut seq = 0;
    let mut lines = Vec::new();
    let mut play = |g: &mut optcg_core::Game, a: &Action| {
        let events = g.apply(a).expect("an offered move");
        lines.extend(log_lines_tracked(g, &events, &mut seq, &mut memory));
    };
    play(&mut g, &Action::Attack(leader));
    for _ in 0..30 {
        if g.decision().options.contains(&Action::EndTurn) {
            break;
        }
        let d = g.decision().clone();
        let at = |f: &dyn Fn(&str) -> bool| d.labels.iter().position(|l| f(l));
        let i = at(&|l| l.contains("Activate the [Trigger]"))
            .or(at(&|l| l.starts_with("Attack ")))
            .or(d.options.iter().position(|o| matches!(o, Action::Pick(_))))
            .unwrap_or(0);
        play(&mut g, &d.options[i].clone());
    }
    lines
}

/// The sim puts a used [Trigger] card in the trash (D010), and its "add this card to your hand" takes
/// it out from there (game 66 at 117: `RZ1|482|1|OP12-109|6|10|1|3`), where anyone sees the card:
/// the reveal tracker counts it as seen in the hand.
#[test]
fn a_trigger_card_added_to_the_hand_comes_from_the_trash() {
    for id in ["OP12-109", "OP07-102"] {
        let lines = use_trigger(id);
        let own: Vec<[String; 4]> = moves(&lines).into_iter().filter(|m| m[1] == id).collect();
        let shape = |from: &str, to: &str| [String::from("2"), id.to_owned(), from.to_owned(), to.to_owned()];
        assert_eq!(own, [shape("3", "1"), shape("1", "6"), shape("6", "1")], "{id}: {lines:?}");
    }
}

/// An Event that reveals the top card is not itself revealed: the sim names only the card on the
/// deck (game 127 at 127, OP12-058; the readable lines are "Rest 9 Don" and "revealed: CARD").
#[test]
fn an_event_that_reveals_the_top_card_does_not_reveal_itself_in_the_log() {
    let mut g = Scenario::new(set_db("1.46b"), ["OP02-001", "OP17-039"])
        .turn(6, P0)
        .hand(P0, &["OP12-058"])
        .deck(P0, &["OP08-049"; 10])
        .deck(P1, &[F; 10])
        .life(P0, &[F; 3])
        .life(P1, &[F; 3])
        .don(P0, 10, 0, 0)
        .build();
    let event = g.zone(P0, ZoneKind::Hand)[0].0;
    let mut memory = LogMemory::new(&g);
    let events = g.apply(&Action::Activate { card: event, choice: 0 }).expect("the Event");
    let lines = log_lines_tracked(&g, &events, &mut 0, &mut memory);
    let revealed: Vec<&String> = lines.iter().filter(|l| l.contains(" revealed: ")).collect();
    assert_eq!(revealed.len(), 1, "{lines:?}");
    assert!(revealed[0].ends_with("revealed: Speed Jil [<mark><link=\"OP08-049\">OP08-049</link></mark>]"), "{revealed:?}");
    let _ = P1;
}
