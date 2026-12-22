//! Zach's board and log (P0 = Zach, P1 = the bot) when the bot uses or takes one of two like
//! cards, one of which Zach has seen: the two cases must read the same word for word. Each test
//! plays both cases and compares the tray, the hand as shown, and the log line by line.
use optcg_cards::testing::set_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Seat, ZoneKind};
use optcg_play::session::{Session, Waiting};

const F: &str = "OP02-060";
const ME: Seat = Seat::P0;
const BOT: Seat = Seat::P1;

type Seen = Vec<String>;

fn shown(s: &Session, when: &str) -> String {
    let b = s.board(false);
    format!(
        "{when}: tray {:?}, hand as shown {:?} of {}",
        b.tray.as_ref().map(|t| (t.title.clone(), t.cards.iter().map(|c| c.name.clone()).collect::<Vec<_>>())),
        b.opp.hand.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
        b.opp.hand_count
    )
}

/// Zeff reveals the top card of the bot's deck (`c` and a like copy lie on top), a search card
/// looks at five, and the bot takes the copy Zach saw or the one he never saw.
fn look(c: &str, take_seen: bool) -> Seen {
    let g = Scenario::new(set_db("1.46b"), ["OP09-042", "OP17-039"])
        .turn(6, BOT)
        .deck(ME, &[F; 10])
        .deck(BOT, &[c, c, F, F, F, F, F, F, F, F])
        .life(ME, &[F; 5])
        .life(BOT, &[F; 3])
        .field(BOT, &["ST12-013"])
        .hand(BOT, &["OP11-004"])
        .don(ME, 5, 0, 5)
        .don(BOT, 10, 0, 0)
        .build();
    let (seen, other) = (g.zone(BOT, ZoneKind::Deck)[0].0, g.zone(BOT, ZoneKind::Deck)[1].0);
    let zeff = g.zone(BOT, ZoneKind::Characters)[0].0;
    let search = g.zone(BOT, ZoneKind::Hand)[0].0;
    let mut s = Session::around(g, ME);
    let mut out = Vec::new();
    assert!(s.bot_plays(Action::Attack(zeff)));
    let mut played = false;
    for _ in 0..60 {
        if !matches!(s.waiting(), Waiting::Bot) {
            let o = s.options();
            let i = o.iter().position(|o| o.label.contains("Don't") || o.label.contains("Resolve")).unwrap_or(0);
            let n = s.serial();
            s.choose(n, i).unwrap();
            continue;
        }
        let d = s.game().decision().clone();
        let at = |w: &str| d.labels.iter().position(|l| l.contains(w));
        if d.options.contains(&Action::EndTurn) {
            if played {
                out.push(shown(&s, "after the search"));
                break;
            }
            out.push(shown(&s, "before the search"));
            played = true;
            assert!(s.bot_plays(Action::Deploy(search)));
            out.push(shown(&s, "while the bot looks at 5"));
            continue;
        }
        let want = Action::Pick(if take_seen { seen } else { other });
        if s.game().arranging(BOT).is_some() {
            out.push(shown(&s, "while it puts the rest back"));
        }
        let i = if played && d.options.contains(&want) && s.game().arranging(BOT).is_none() {
            d.options.iter().position(|o| *o == want).unwrap()
        } else {
            at("TopDeckToTop").or(at("Attack ")).or(at("Done")).or(at("Keep the rest")).unwrap_or(0)
        };
        assert!(s.bot_plays(d.options[i]));
    }
    out.extend(s.log().iter().map(|l| format!("log: {}", l.text)));
    out
}

#[test]
fn the_tray_and_the_log_do_not_tell_which_like_copy_the_bot_took() {
    for c in ["OP13-093", "OP06-051", "EB03-018"] {
        let (a, b) = (look(c, true), look(c, false));
        assert!(a.len() > 5, "{c}: something was seen: {a:?}");
        assert_eq!(a, b, "{c}: the copy Zach saw / the copy he never saw");
    }
}

/// The bot holds two like cards, Zach has seen one in its hand, and the bot uses one of them
/// (a Character into a full area, an Event): the log lines are the same either way.
fn used(x: &str, use_seen: bool) -> Seen {
    let g = Scenario::new(set_db("1.46b"), ["OP09-042", "OP17-039"])
        .turn(6, BOT)
        .deck(ME, &[F; 10])
        .deck(BOT, &[x, F, F, F, F, F, F, F, F, F])
        .life(ME, &[F; 5])
        .life(BOT, &[F; 3])
        .field(ME, &[F])
        .field(BOT, &[F; 4])
        .hand(BOT, &["OP11-004", x, F, F])
        .don(ME, 5, 0, 5)
        .don(BOT, 10, 0, 0)
        .build();
    let found = g.zone(BOT, ZoneKind::Deck)[0].0;
    let held = g.zone(BOT, ZoneKind::Hand)[1].0;
    let search = g.zone(BOT, ZoneKind::Hand)[0].0;
    let mut s = Session::around(g, ME);
    assert!(s.bot_plays(Action::Deploy(search)));
    let (mut used, mut from) = (false, 0);
    for _ in 0..40 {
        if !matches!(s.waiting(), Waiting::Bot) {
            let o = s.options();
            let i = o.iter().position(|o| o.label.contains("Don't")).unwrap_or(0);
            let n = s.serial();
            s.choose(n, i).unwrap();
            continue;
        }
        let d = s.game().decision().clone();
        if d.options.contains(&Action::EndTurn) {
            if used {
                break;
            }
            let uid = if use_seen { found } else { held };
            let i = d
                .options
                .iter()
                .position(|o| matches!(o, Action::Deploy(u) | Action::Activate { card: u, .. } if *u == uid))
                .expect("it can be used");
            from = s.log().len();
            used = true;
            assert!(s.bot_plays(d.options[i]));
            continue;
        }
        // Whichever of the two like cards is still to be had: the same choice in both cases.
        let i = d.options.iter().position(|o| *o == Action::Pick(found) || *o == Action::Pick(held)).unwrap_or(0);
        assert!(s.bot_plays(d.options[i]));
    }
    s.log().iter().skip(from).map(|l| l.text.clone()).collect()
}

#[test]
fn the_log_does_not_tell_which_like_copy_of_the_hand_the_bot_used() {
    for x in ["OP06-051", "OP13-020"] {
        let (a, b) = (used(x, true), used(x, false));
        assert!(a.iter().any(|l| l.contains("revealed")), "{x}: the card is told: {a:?}");
        assert_eq!(a, b, "{x}: the copy Zach knows of / the copy he never saw");
    }
}
