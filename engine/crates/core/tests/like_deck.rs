//! Zeff (ST12-013) twice: the top card of a deck is revealed, three cards go back on top in an order
//! the other seat can't see, and the top card is revealed again. Which of two like copies went on
//! top must not change what the other seat knows of the deck.
use optcg_cards::testing::set_db;
use optcg_core::testing::Scenario;
use optcg_core::{Action, Seat, ZoneKind};

const F: &str = "OP02-060";
const C: &str = "OP10-052";
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;

/// What P0 knows of P1's deck at four moments, with `seen_first` choosing the copy P0 saw to go
/// back on top, or its like copy.
fn run(seen_first: bool) -> Vec<(usize, u8)> {
    let db = set_db("1.46b");
    let mut g = Scenario::new(db.clone(), ["OP09-042", "OP17-039"])
        .turn(6, P1)
        .deck(P0, &[F; 10])
        .deck(P1, &[C, C, F, F, F, F, F, F, F, F])
        .life(P0, &[F; 5])
        .life(P1, &[F; 3])
        .field(P1, &["ST12-013", "ST12-013"])
        .hand(P1, &["ST12-013"])
        .don(P0, 5, 0, 5)
        .don(P1, 10, 0, 0)
        .build();
    let seen = g.zone(P1, ZoneKind::Deck)[0].0;
    let zeffs: Vec<_> = g.zone(P1, ZoneKind::Characters).iter().map(|x| x.0).collect();
    let hand = g.zone(P1, ZoneKind::Hand)[0].0;
    let know = |g: &optcg_core::Game| {
        let known = g
            .zone(P1, ZoneKind::Deck)
            .iter()
            .filter(|(u, i)| db.def(*i).id == C && g.card(*u).known[0].identity)
            .count();
        (known, *g.view(P0).opp_pool.get(&db.idx(C).unwrap()).unwrap_or(&0))
    };
    let mut seen_at = Vec::new();
    let mut step = 0;
    g.apply(&Action::Attack(zeffs[0])).unwrap();
    for _ in 0..60 {
        let d = g.decision().clone();
        let at = |w: &str| d.labels.iter().position(|l| l.contains(w));
        let main = d.options.contains(&Action::EndTurn);
        if main && step == 0 {
            seen_at.push(know(&g));
            g.apply(&Action::Deploy(hand)).unwrap();
            step = 1;
            continue;
        }
        if main && step == 1 {
            seen_at.push(know(&g));
            g.apply(&Action::Attack(zeffs[1])).unwrap();
            step = 2;
            continue;
        }
        if main {
            seen_at.push(know(&g));
            break;
        }
        if step == 2 && d.labels.iter().any(|l| l.contains("Done")) {
            seen_at.push(know(&g));
        }
        let want = if seen_first {
            seen
        } else {
            g.zone(P1, ZoneKind::Deck).iter().map(|x| x.0).find(|u| *u != seen && db.def(g.card(*u).card).id == C).unwrap_or(seen)
        };
        let i = if g.arranging(P1).is_some() {
            d.options.iter().position(|o| *o == Action::Pick(want)).unwrap_or(0)
        } else {
            at("TopDeckToTop").or(at("on top of the deck")).or(at("Attack ")).or(at("Done")).or(at("Don't block")).or(at("Resolve the attack")).unwrap_or(0)
        };
        g.apply(&d.options[i]).unwrap();
    }
    seen_at
}

#[test]
fn what_is_known_of_a_deck_does_not_depend_on_which_like_copy_went_on_top() {
    let (a, b) = (run(true), run(false));
    assert!(a.len() >= 4, "the four moments were reached: {a:?}");
    assert_eq!(a, b);
    assert!(a.iter().all(|&(known, _)| known >= 1), "the revealed copy is known at every moment: {a:?}");
}
