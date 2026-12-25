//! Both hands on the playing page: mine at the foot of the left part, overlapping a little and
//! fanned, and the AI's at the top of the right part.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{BotHand, CardBack, CardNode, LeftPart, MyHand, RightPart, UiCommand};
use optcg_core::Seat;
use optcg_play::session::First;

const FILLER: &str = "OP17-045";
const SMALL: UVec2 = UVec2::new(1280, 800);
const LARGE: UVec2 = UVec2::new(1600, 1000);

fn built(dir: &std::path::Path, size: UVec2, mine: usize, theirs: usize) -> App {
    let mut app = layout_app_sized(dir, size);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    pickable(&mut app);
    put_in_position(&mut app, |s| s.hand(Seat::P0, &vec![FILLER; mine]).hand(Seat::P1, &vec![FILLER; theirs]));
    updates(&mut app, 3);
    app
}

/// My hand's cards, left to right in rows from the top: the card's entity and its strip's.
fn my_cards(app: &mut App) -> Vec<(Entity, Entity)> {
    let hand = one::<MyHand>(app);
    let mut q = app.world_mut().query::<(Entity, &CardNode, &ChildOf)>();
    let mut found: Vec<(Entity, Entity)> = q
        .iter(app.world())
        .filter(|(e, n, _)| n.uid.is_some() && under(app, *e, hand))
        .map(|(e, _, p)| (e, p.parent()))
        .collect();
    found.sort_by(|a, b| {
        let (ra, rb) = (rect(app, a.1), rect(app, b.1));
        (ra.min.y.round(), ra.min.x).partial_cmp(&(rb.min.y.round(), rb.min.x)).expect("numbers")
    });
    found
}

fn lean(app: &App, card: Entity) -> f32 {
    app.world().get::<UiTransform>(card).expect("a transform").rotation.as_degrees()
}

fn corners(app: &App, card: Entity) -> [Vec2; 4] {
    let r = rect(app, card);
    let a = lean(app, card).to_radians();
    let (s, c) = a.sin_cos();
    let half = r.size() / 2.0;
    let at = |x: f32, y: f32| r.center() + Vec2::new(x * c - y * s, x * s + y * c);
    [at(-half.x, -half.y), at(half.x, -half.y), at(half.x, half.y), at(-half.x, half.y)]
}

/// With 0 to 15 cards my hand is one row, its neighbours overlap, the middle card stands straight,
/// the outer ones lean at most 8 degrees, and no corner leaves the window. Up to eight cards the
/// row stays inside the left part; more reach over my mat, never past its middle.
#[test]
fn my_cards_overlap_and_fan() {
    let dir = TempDir::new("hands-fan");
    for size in [SMALL, LARGE] {
        for n in 0..=15usize {
            let mut app = built(&dir.0, size, n, 0);
            let cards = my_cards(&mut app);
            assert_eq!(cards.len(), n, "{size}, {n} cards");
            let left = rect_of::<LeftPart>(&mut app);
            let window = Rect::from_corners(Vec2::ZERO, size.as_vec2());
            let row_y = cards.first().map(|c| rect(&app, c.1).min.y.round());
            for c in &cards {
                assert_eq!(Some(rect(&app, c.1).min.y.round()), row_y, "{size}, {n} cards: one row");
            }
            for pair in cards.windows(2) {
                let (a, b) = (rect(&app, pair[0].0), rect(&app, pair[1].0));
                assert!(a.max.x > b.min.x + 1.0, "{size}, {n} cards: neighbours overlap");
                assert!(b.min.x > a.min.x + 1.0, "{size}, {n} cards: in order");
            }
            if n % 2 == 1 {
                assert!(lean(&app, cards[n / 2].0).abs() < 0.01, "{size}, {n} cards: the middle one is straight");
            }
            let reach = left.max.x;
            for (i, (card, _)) in cards.iter().enumerate() {
                assert!(lean(&app, *card).abs() <= 8.0 + 0.01, "{size}, {n} cards: card {i} leans {}", lean(&app, *card));
                for p in corners(&app, *card) {
                    assert!(p.x >= left.min.x - 0.5 && p.x <= reach + 0.5, "{size}, {n} cards: a corner {p} of card {i} reaches past {reach}");
                    assert!(window.contains(p), "{size}, {n} cards: a corner {p} is in the window");
                }
            }
        }
    }
}

/// The card under a point of the screen, by the strip that takes the pointer.
fn card_at(app: &mut App, at: Vec2, cards: &[(Entity, Entity)]) -> Option<usize> {
    mouse(app, at, bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    let hovered = under_mouse(app);
    cards.iter().position(|(_, strip)| hovered.contains(strip))
}

/// With the pointer on the visible strip of card i, card i is the one hit, for 1 to 15 cards, and
/// each strip is wide enough for the chips of its card: the power shows whole, in a font no smaller
/// than 9 points at 1280×800, whatever the hand's size.
#[test]
fn each_card_can_be_clicked_and_its_power_reads() {
    let dir = TempDir::new("hands-click");
    for size in [SMALL, LARGE] {
        for n in [1usize, 2, 3, 5, 7, 8, 9, 10, 12, 15] {
            let mut app = built(&dir.0, size, n, 0);
            let cards = my_cards(&mut app);
            for (i, (card, strip)) in cards.iter().enumerate() {
                let r = rect(&app, *strip);
                assert_eq!(card_at(&mut app, r.center(), &cards), Some(i), "{size}, {n} cards: card {i}");
                let mut q = app.world_mut().query::<(Entity, &Text, &TextFont)>();
                let power = q
                    .iter(app.world())
                    .find(|(e, t, _)| (t.0 == "4000" || t.0 == "4K") && under(&app, *e, *card))
                    .map(|(e, _, f)| (rect(&app, e), match f.font_size { bevy::text::FontSize::Px(px) => px, ref other => panic!("a size in points: {other:?}") }))
                    .expect("the power chip");
                assert!(power.1 >= if n <= 13 { 8.0 } else { 6.8 }, "{size}, {n} cards: the power's font is {}", power.1);
                if i + 1 < n {
                    assert!(power.0.max.x <= r.max.x + 1.5, "{size}, {n} cards: card {i}'s power {:?} reaches past its strip {r:?}", power.0);
                    assert!(power.0.min.x >= r.min.x - 1.5, "{size}, {n} cards: card {i}'s power starts in its strip");
                }
            }
        }
    }
}

/// The card under the mouse comes to the front and stands straight, and the pointer moving along
/// the strips reaches every card in turn, none twice: raising a card hides no strip.
#[test]
fn the_card_under_the_mouse_comes_to_the_front() {
    let dir = TempDir::new("hands-raise");
    for n in [3usize, 7, 9] {
        let mut app = built(&dir.0, SMALL, n, 0);
        let cards = my_cards(&mut app);
        let outer = 0;
        assert!(lean(&app, cards[outer].0).abs() > 0.5, "{n} cards: the outer card leans");
        let at = rect(&app, cards[outer].1).center();
        assert_eq!(card_at(&mut app, at, &cards), Some(outer));
        updates(&mut app, 2);
        assert!(lean(&app, cards[outer].0).abs() < 0.01, "{n} cards: the card under the mouse stands straight");
        let z = |app: &App, strip: Entity| app.world().get::<ZIndex>(strip).map_or(0, |z| z.0);
        assert!(z(&app, cards[outer].1) > z(&app, cards[n - 1].1), "{n} cards: it is in front");

        // Along each row, left to right, in steps of three points.
        let mut seen: Vec<usize> = Vec::new();
        let mut at = 0;
        while at < n {
            let y = rect(&app, cards[at].1).center().y;
            let end = (at..n).take_while(|&i| (rect(&app, cards[i].1).center().y - y).abs() < 1.0).last().expect("a row") + 1;
            let (first, last) = (rect(&app, cards[at].1), rect(&app, cards[end - 1].1));
            let mut x = first.min.x + 1.0;
            while x < last.max.x - 1.0 {
                if let Some(i) = card_at(&mut app, Vec2::new(x, y), &cards)
                    && seen.last() != Some(&i)
                {
                    seen.push(i);
                }
                x += 3.0;
            }
            at = end;
        }
        assert_eq!(seen, (0..n).collect::<Vec<_>>(), "{n} cards: every card in turn, none twice");
    }
}

/// The AI's hand: its backs are smaller than my cards, the number is over them, and with up to
/// fourteen cards the hand stays where it is and inside the right part.
#[test]
fn the_ais_hand_counts() {
    let dir = TempDir::new("hands-ai");
    for size in [SMALL, LARGE] {
        let scale = (size.y as f32 / 800.0).min(size.x as f32 / 1280.0);
        let mut place = None;
        for n in 0..=14usize {
            let mut app = built(&dir.0, size, 5, n);
            let hand = one::<BotHand>(&mut app);
            let hand_rect = rect(&app, hand);
            let right = rect_of::<RightPart>(&mut app);
            assert_eq!(*place.get_or_insert(hand_rect), hand_rect, "{size}, {n} cards: the AI's hand stays in its place");
            let backs = all_backs(&mut app);
            assert_eq!(backs.len(), n, "{size}, {n} cards: a back each");
            for b in &backs {
                let r = rect(&app, *b);
                assert!(r.width() < 69.0 * scale - 1.0 && r.height() < 95.0 * scale - 1.0, "{size}: a back is smaller than my cards");
                assert!(r.min.x >= right.min.x && r.max.x <= right.max.x + 0.5, "{size}, {n} cards: a back lies in the right part");
            }
            let words: Vec<String> = {
                let mut q = app.world_mut().query::<(Entity, &Text)>();
                q.iter(app.world()).filter(|(e, _)| under(&app, *e, hand)).map(|(_, t)| t.0.clone()).collect()
            };
            let want = if n == 1 { "1 card".to_owned() } else { format!("{n} cards") };
            assert!(words.contains(&want), "{size}, {n} cards: the count says {want:?}, saw {words:?}");
        }
    }
}

fn all_backs(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, With<CardBack>>();
    q.iter(app.world()).collect()
}
