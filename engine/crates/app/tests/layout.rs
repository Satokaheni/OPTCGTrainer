//! The board laid out by Bevy's own UI layout, without a window, mostly at 1280×800: card sizes,
//! the table's frame (ruling R55): a margin on each side of the mats and the banner between them,
//! the bot's hand and End turn in the right margin, my hand in the left (rulings R48 and R49), the
//! cards of the moment small in the banner (ruling R61), the mats with a DON!! row of their own
//! (rulings R50 and R51) and the trash look in the pop-up window (ruling R61), in windows from
//! 1280×800 to 1280×1024 and wide.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    AtRandom, PlayerLabel, AttachedDon, AttackArrow, Banner, BotHand, BotSpeed, CardBack, MoveSpot, CardNode,
    BANNER_CARD, BannerCard, CostDon, DeckPile, DonDeckPile, EndTurnButton, HiddenLists, KnownCard, LeftMargin,
    LifeCard, LogSection, Mat, MyHand, OptionButton, PromptLines, PutBackButton, PutBackCard,
    RightMargin, SIDE_PANEL, SidePanel, StatusBadge, StepText, TOOLS_PANEL, ToolsPanel,
    TrashPile, TuckedDon, UiCommand, Whose, Zone, ZoneName,
    LogButton, POPUP_CARD, PopUpBar, PopUpCards, PopUpTitle, PopUpWindow,
    HideButton, ToolsButton, TurnChip, WINDOW_INSET,
    CloseReplayButton, OlderRulesNote, PlayFromHereButton, ReplayBar, ReplaySlider, TransportButton,
};
use optcg_cards::CardIdx;
use optcg_core::rng::Rng;
use optcg_core::testing::Scenario;
use optcg_core::{Seat, Uid};
use optcg_play::session::{First, GameSetup, Session, Waiting};

/// Task 7's heights at 1280×800, after its fix round: field, Leader and hand cards were 76
/// points tall, and the DON!! cards and the small piles 44.
const BEFORE_FULL: f32 = 76.0;
const BEFORE_SMALL: f32 = 44.0;
/// My hand's cards at 1280×800 since Task 8: 69×95, five points apart.
const HAND: Vec2 = Vec2::new(69.0, 95.0);
const HAND_GAP: f32 = 5.0;
const WINDOW: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::new(1280.0, 800.0),
};

/// A window the board is laid out in, in points.
#[derive(Clone, Copy, Debug)]
struct Shape(UVec2);

const SMALLEST: Shape = Shape(UVec2::new(1280, 800));
/// Taller than 16:10, down to 5:4, and wide.
const OTHER_SHAPES: [Shape; 3] = [
    Shape(UVec2::new(1280, 1000)),
    Shape(UVec2::new(1280, 1024)),
    Shape(UVec2::new(1600, 900)),
];

impl Shape {
    fn rect(self) -> Rect {
        Rect::from_corners(Vec2::ZERO, self.0.as_vec2())
    }

    /// How much bigger my hand row is than at 1280×800: it grows with the window's height, as
    /// far as the width keeps 1280×800's proportions, since the table takes a share of the width.
    fn scale(self) -> f32 {
        let size = self.0.as_vec2();
        (size.y / 800.0).min(size.x / 1280.0)
    }
}
/// More games for the rarer positions: trays, put-backs and the bot's effects.
const MORE_GAMES: [(&str, &str, u64); 4] = [
    ("rocks", "buggy_user", 1),
    ("buggy_user", "rocks", 2),
    ("buggy_user", "rocks", 3),
    ("rocks", "buggy_user", 4),
];

fn entities<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, F>();
    q.iter(app.world()).collect()
}

fn overlap(a: Rect, b: Rect) -> bool {
    let i = a.intersect(b);
    i.width() > 0.5 && i.height() > 0.5
}

/// Sizes the same but for layout's rounding to whole points.
fn near(a: Vec2, b: Vec2) -> bool {
    (a - b).abs().max_element() <= 1.0
}

fn inside(outer: Rect, r: Rect) -> bool {
    r.min.x >= outer.min.x - 0.5
        && r.min.y >= outer.min.y - 0.5
        && r.max.x <= outer.max.x + 0.5
        && r.max.y <= outer.max.y + 0.5
}

/// Plays each game from the start to move 240 or its end, my picks random, and calls `at` at
/// every position from move 20 on, laid out at 1280×800.
fn walk(games: &[(&str, &str, u64)], at: impl FnMut(&mut App)) {
    walk_in(SMALLEST, games, at);
}

/// `walk` in a window of `shape`.
fn walk_in(shape: Shape, games: &[(&str, &str, u64)], mut at: impl FnMut(&mut App)) {
    let dir = TempDir::new("layout");
    for &(mine, bots, seed) in games {
        let mut app = layout_app_sized(&dir.0, shape.0);
        let setup = GameSetup {
            mine: deck(&app, mine),
            bots: deck(&app, bots),
            me: Seat::P0,
            first: First::Me,
            seed,
        };
        send(&mut app, UiCommand::Start(setup));
        updates(&mut app, 2);
        play_mut(&mut app).speed = BotSpeed::Step;
        let mut rng = Rng::new(seed);
        while serial(&app) < 240 && !matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            if serial(&app) >= 20 {
                at(&mut app);
            }
            if play(&app).session.waiting() == Waiting::Bot {
                send(&mut app, UiCommand::NextBotMove);
                app.update();
            } else {
                update_choosing(&mut app, &mut rng);
            }
            app.update();
        }
    }
}

/// Walks `GAMES` and calls `check` at every position, then again with Show everything on and the
/// trash look open at every tenth move. Returns how many positions it met, and how many showed
/// a tray, a put-back, an effect step and the lists.
fn walk_the_table(mut check: impl FnMut(&mut App)) -> (usize, [usize; 4]) {
    let mut checked = 0;
    let (mut trays, mut put_backs, mut steps, mut lists) = (0, 0, 0, 0);
    walk(&GAMES, |app| {
        check(app);
        checked += 1;
        let board = play(app).session.board(false);
        trays += usize::from(board.tray.is_some());
        put_backs += usize::from(board.arrange.is_some());
        steps += usize::from(board.step.is_some());
        if serial(app).is_multiple_of(10) {
            // Show everything and the trash look fit too.
            send(app, UiCommand::ToggleShowAll);
            send(app, UiCommand::ShowTrash(Some(Whose::Mine)));
            app.update();
            check(app);
            send(app, UiCommand::ToggleShowAll);
            send(app, UiCommand::ShowTrash(None));
            app.update();
            lists += 1;
        }
    });
    (checked, [trays, put_backs, steps, lists])
}

/// The table fits at every position of the walked games, with Show everything and the trash look
/// open too: every box of a mat lies inside its zone, and the zones, both hands and the banner lie
/// inside the window and clear of each other.
#[test]
fn the_table_fits_every_position() {
    let (checked, [trays, put_backs, steps, lists]) = walk_the_table(check);
    assert!(checked >= 200, "{checked} positions checked");
    // The tall prompts came up: cards to look at, a put-back row, an effect step.
    assert!(
        trays > 0 && put_backs > 0 && steps > 0 && lists > 10,
        "trays {trays}, put-backs {put_backs}, steps {steps}, lists {lists}"
    );
}

/// Ruling R57 keeps R51's floor: at 1280×800 with both panels closed (the top bar is gone and the
/// table takes the whole window), every card on the mats is at least 74×102, and every card of my
/// hand and of the mats is at least 25% taller than before.
#[test]
fn mat_cards_stay_large() {
    let (checked, _) = walk_the_table(check_floors);
    assert!(checked >= 200, "{checked} positions checked");
    let mut seen = 0;
    walk(&GAMES, |app| {
        assert!(
            !play(app).tools_open && !play(app).log_open,
            "both panels are closed"
        );
        let menus = entities::<With<MoveSpot>>(app);
        for (whose, name) in [Whose::Mine, Whose::Bots].into_iter().flat_map(|w| {
            [
                ZoneName::Characters,
                ZoneName::Leader,
                ZoneName::Stage,
                ZoneName::Trash,
                ZoneName::CostArea,
                ZoneName::Deck,
                ZoneName::Life,
            ]
            .map(|n| (w, n))
        }) {
            let zone = zone_of(app, whose, name);
            let mut cards = under_of::<CardNode>(app, zone);
            cards.extend(under_of::<CostDon>(app, zone));
            cards.extend(under_of::<DeckPile>(app, zone));
            cards.extend(under_of::<LifeCard>(app, zone));
            for card in cards {
                if menus.iter().any(|&m| under(app, card, m)) {
                    continue;
                }
                let s = sides(turned(app, card));
                assert!(
                    s.x >= LARGE_MAT_CARD.x - 0.5 && s.y >= LARGE_MAT_CARD.y - 0.5,
                    "move {}: a mat card is {s:?}, want at least {LARGE_MAT_CARD:?}",
                    serial(app)
                );
                seen += 1;
            }
        }
    });
    assert!(seen > 1000, "{seen} mat cards checked");
}

/// The texts under `root`, for a failure message.
fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let all: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
    all.into_iter()
        .filter(|(e, _)| under(app, *e, root))
        .map(|(_, t)| t)
        .collect()
}

/// The mat of `whose`: the one that holds its Characters.
fn mat(app: &mut App, whose: Whose) -> Rect {
    let mut q = app.world_mut().query::<(Entity, &Mat)>();
    let mat = q
        .iter(app.world())
        .find(|(_, m)| m.0 == whose)
        .map(|(e, _)| e)
        .expect("a mat");
    rect(app, mat)
}

fn check(app: &mut App) {
    check_in(app, SMALLEST);
}

/// The 25% floors at one position: every card on the mats and in my hand is at least 25% taller
/// than before, and so are the decks, Life cards and DON!! cards.
fn check_floors(app: &mut App) {
    let at = format!("move {}", serial(app));
    let zones = entities::<With<Zone>>(app);
    let hand = one::<MyHand>(app);
    for card in entities::<With<CardNode>>(app) {
        let table = zones.iter().any(|&z| under(app, card, z)) || under(app, card, hand);
        if !table || app.world().get::<LifeCard>(card).is_some() {
            continue;
        }
        let floor = BEFORE_FULL * 1.25;
        let h = rect(app, card).height();
        assert!(h >= floor, "{at}: a card {h} tall, want {floor}");
    }
    for card in entities::<Or<(With<DeckPile>, With<LifeCard>)>>(app) {
        let h = rect(app, card).height();
        assert!(
            h >= BEFORE_FULL * 1.25,
            "{at}: a deck or Life card {h} tall"
        );
    }
    for small in entities::<Or<(With<CostDon>, With<DonDeckPile>)>>(app) {
        let h = rect(app, small).height();
        assert!(h >= BEFORE_SMALL * 1.25, "{at}: a DON!! card {h} tall");
    }
}

/// One position in a window of `shape`: every box of a mat lies inside its zone, the zones, both
/// hands and the banner lie inside the window and clear of each other, and the banner lies between
/// the mats.
fn check_in(app: &mut App, shape: Shape) {
    let at = format!("{:?} move {}", shape.0, serial(app));
    let window = shape.rect();
    let zones = entities::<With<Zone>>(app);
    let hand = one::<MyHand>(app);
    for &zone in &zones {
        let name = app.world().get::<Zone>(zone).expect("zone").name;
        let whose = app.world().get::<Zone>(zone).expect("zone").whose;
        let z = rect(app, zone);
        // Layout rounds each box to whole points, so at a scale such as 0.94 or 1.125 a box can end a
        // point past its zone.
        for r in zone_boxes(app, whose, name).into_iter().skip(1) {
            assert!(
                inside(z.inflate(1.0), r),
                "{at}: a box {r:?} leaves {whose:?}'s {name:?} {z:?}"
            );
        }
    }
    let mut parts: Vec<(String, Rect)> = zones
        .iter()
        .map(|&z| {
            (
                format!("{:?}", app.world().get::<Zone>(z).expect("zone")),
                rect(app, z),
            )
        })
        .collect();
    let banner_entity = one::<Banner>(app);
    let (bots_hand, banner, mine) = (
        rect_of::<BotHand>(app),
        rect(app, banner_entity),
        rect(app, hand),
    );
    parts.push(("the bot's hand".to_owned(), bots_hand));
    parts.push(("the banner".to_owned(), banner));
    parts.push(("my hand".to_owned(), mine));
    for (name, r) in &parts {
        assert!(
            window.contains(r.min) && window.contains(r.max),
            "{at}: {name} at {r:?} is off the window"
        );
    }
    for (i, (a, ra)) in parts.iter().enumerate() {
        for (b, rb) in &parts[i + 1..] {
            assert!(!overlap(*ra, *rb), "{at}: {a} {ra:?} overlaps {b} {rb:?}");
        }
    }
    // The banner lies between the mats, and cuts what it holds at its sides.
    let clips = app
        .world()
        .get::<Node>(banner_entity)
        .expect("a node")
        .overflow
        .x;
    assert_eq!(
        clips,
        OverflowAxis::Clip,
        "{at}: the banner cuts what reaches past it"
    );
    let (bots, mine_mat) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
    if banner.min.y < bots.max.y - 0.5 || banner.max.y > mine_mat.min.y + 0.5 {
        let content = texts_under(app, banner_entity);
        panic!(
            "{at}: the banner {banner:?} leaves the room between the mats {bots:?} {mine_mat:?}; \
             it holds {content:?}"
        );
    }
}

/// What shows of `entity`: its rectangle, cut by each ancestor that clips or scrolls, up to the
/// first node that overrides the clipping it inherits.
fn visible(app: &App, entity: Entity) -> Rect {
    let mut r = rect(app, entity);
    let mut at = entity;
    while app.world().get::<bevy::ui::OverrideClip>(at).is_none()
        && let Some(parent) = app.world().get::<ChildOf>(at)
    {
        at = parent.parent();
        let Some(node) = app.world().get::<Node>(at) else {
            continue;
        };
        let clip = rect(app, at);
        if node.overflow.x != OverflowAxis::Visible {
            r.min.x = r.min.x.max(clip.min.x);
            r.max.x = r.max.x.min(clip.max.x);
        }
        if node.overflow.y != OverflowAxis::Visible {
            r.min.y = r.min.y.max(clip.min.y);
            r.max.y = r.max.y.min(clip.max.y);
        }
    }
    r
}

/// Whether all of `entity` shows.
fn whole(app: &App, entity: Entity) -> bool {
    near(visible(app, entity).size(), rect(app, entity).size())
}

/// A card box: its entity, uid, card and rectangle.
type RowCard = (Entity, Option<Uid>, CardIdx, Rect);

/// The card boxes under `root` in reading order: row by row from the top, left to right.
fn cards_under(app: &mut App, root: Entity) -> Vec<RowCard> {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    let all: Vec<(Entity, Option<Uid>, CardIdx)> = q
        .iter(app.world())
        .map(|(e, c)| (e, c.uid, c.card))
        .collect();
    let mut cards: Vec<RowCard> = all
        .into_iter()
        .filter(|&(e, ..)| under(app, e, root))
        .map(|(e, uid, card)| (e, uid, card, rect(app, e)))
        .collect();
    cards.sort_by(|a, b| {
        (a.3.center().y.round(), a.3.min.x)
            .partial_cmp(&(b.3.center().y.round(), b.3.min.x))
            .expect("placed")
    });
    cards
}

/// My hand's card boxes, row by row from the top, each row left to right.
fn hand_rows(app: &mut App) -> Vec<Vec<RowCard>> {
    let hand = one::<MyHand>(app);
    let mut rows: Vec<Vec<RowCard>> = Vec::new();
    for card in cards_under(app, hand) {
        match rows.last_mut() {
            Some(row) if (row[0].3.center().y - card.3.center().y).abs() < 1.0 => row.push(card),
            _ => rows.push(vec![card]),
        }
    }
    rows
}

/// The small cards in the banner (ruling R61), in reading order.
fn banner_cards(app: &mut App) -> Vec<RowCard> {
    let banner = one::<Banner>(app);
    cards_under(app, banner)
        .into_iter()
        .filter(|c| app.world().get::<BannerCard>(c.0).is_some())
        .collect()
}

/// Whether the pop-up window shows this moment: a search, a put-back, a [Trigger], a trash pick or
/// a pick (rulings R59 and R60).
fn windowed(board: &optcg_play::board::Board) -> bool {
    board.popup.is_some()
}

/// What the banner's cards are (rulings R31, R34 and R61): the card resolving, either seat's,
/// until the game is over; then, while I decide and no window shows them, the cards the effect
/// shows me. Nothing of the bot's effect but its card.
fn wanted_banner(app: &App) -> Vec<(Option<Uid>, CardIdx)> {
    let board = play(app).session.board(false);
    let over = matches!(play(app).session.waiting(), Waiting::Over(_));
    let mut want: Vec<(Option<Uid>, CardIdx)> = board
        .resolving
        .iter()
        .filter(|_| !over)
        .map(|b| (b.uid, b.card))
        .collect();
    if board.my_decision && !windowed(&board) {
        want.extend(
            board
                .tray
                .iter()
                .flat_map(|t| &t.cards)
                .map(|b| (b.uid, b.card)),
        );
    }
    want
}

/// The banner's cards at one position (ruling R61): `wanted_banner`, in order, each `BANNER_CARD`
/// grown by the window's scale, inside the banner's height, the first whole, and every one clear
/// of the banner's words, which stay centered between them.
fn check_banner_cards(app: &mut App, shape: Shape) {
    let at = format!("{:?} move {}", shape.0, serial(app));
    let cards = banner_cards(app);
    assert_eq!(
        cards.iter().map(|c| (c.1, c.2)).collect::<Vec<_>>(),
        wanted_banner(app),
        "{at}: the cards in the banner"
    );
    let banner_entity = one::<Banner>(app);
    let banner = rect(app, banner_entity);
    let words = rect_of::<PromptLines>(app);
    let want = Vec2::new(BANNER_CARD.0, BANNER_CARD.1) * shape.scale();
    for (i, &(e, _, card, r)) in cards.iter().enumerate() {
        assert!(
            near(r.size(), want),
            "{at}: card {card:?} in the banner is {:?}, want {want:?}",
            r.size()
        );
        assert!(
            r.min.y >= banner.min.y - 0.5 && r.max.y <= banner.max.y + 0.5,
            "{at}: card {card:?} at {r:?} is outside the banner {banner:?}"
        );
        assert!(i > 0 || whole(app, e), "{at}: the first card shows whole");
        let v = visible(app, e);
        if v.width() > 0.5 {
            assert!(
                v.max.x <= words.min.x + 0.5,
                "{at}: card {card:?} at {v:?} reaches the words {words:?}"
            );
        }
    }
}

/// What a check of the margins met.
#[derive(Default)]
struct Met {
    /// Hand cards that the next card of their row covers in part.
    fanned: usize,
    /// Positions with my hand in two rows.
    two_rows: usize,
    /// Positions with End turn offered.
    end_turn: usize,
}

/// End turn's button, when it is offered.
fn board_end_turn(app: &mut App) -> Option<Entity> {
    let index = play(app)
        .session
        .options()
        .into_iter()
        .find(|o| o.action == optcg_core::Action::EndTurn)?
        .index;
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    q.iter(app.world())
        .find(|(_, b)| b.index == index)
        .map(|(e, _)| e)
}

/// The margins at one position in a window of `shape` (rulings R49, R55 and R61), and the banner's
/// cards. The left margin lies left of both mats and holds my hand; the right margin lies right of
/// them and holds the bot's hand, then End turn, top to bottom. My hand holds my hand's cards in
/// order, row by row, in one row or two, at hand size: each shows at least 24 points of its width
/// while I hold ten or fewer (10 with more), and the last of a row shows whole. Every button of
/// the margins shows whole inside its margin, End turn on one line.
fn check_margins(app: &mut App, shape: Shape, met: &mut Met) {
    let at = format!("{:?} move {}", shape.0, serial(app));
    let scale = shape.scale();
    let hand_size = HAND * scale;
    let board = play(app).session.board(false);
    let (left_entity, right_entity) = (one::<LeftMargin>(app), one::<RightMargin>(app));
    let (left, right) = (rect(app, left_entity), rect(app, right_entity));
    for (name, margin) in [("left", left), ("right", right)] {
        assert!(
            inside(shape.rect(), margin),
            "{at}: the {name} margin {margin:?} leaves the window"
        );
    }
    for whose in [Whose::Bots, Whose::Mine] {
        let m = mat(app, whose);
        assert!(
            left.max.x <= m.min.x + 0.5 && m.max.x <= right.min.x + 0.5,
            "{at}: {whose:?}'s mat {m:?} is between the margins {left:?} {right:?}"
        );
    }
    let bots_hand = rect_of::<BotHand>(app);
    assert!(
        inside(right, bots_hand),
        "{at}: the bot's hand {bots_hand:?} leaves the right margin {right:?}"
    );
    let mine = rect_of::<MyHand>(app);
    assert!(
        inside(left, mine),
        "{at}: my hand {mine:?} leaves the left margin {left:?}"
    );

    let rows = hand_rows(app);
    let n = board.me.hand.len();
    assert_eq!(
        rows.iter().flatten().map(|c| c.1).collect::<Vec<_>>(),
        board.me.hand.iter().map(|b| b.uid).collect::<Vec<_>>(),
        "{at}: my hand, in its order, row by row"
    );
    assert!(rows.len() <= 2, "{at}: my hand takes {} rows", rows.len());
    met.two_rows += usize::from(rows.len() == 2);
    let least = if n <= 10 { 24.0 } else { 10.0 } * scale;
    for row in &rows {
        let boxes: Vec<Entity> = row.iter().map(|c| c.0).collect();
        for (c, strip) in row.iter().zip(strips(app, &boxes, false)) {
            assert!(
                near(c.3.size(), hand_size),
                "{at}: a hand card is {:?}, want {hand_size:?}",
                c.3.size()
            );
            assert!(
                inside(left, c.3),
                "{at}: a hand card {:?} leaves the left margin {left:?}",
                c.3
            );
            assert!(
                strip >= least - 0.5,
                "{at}: a hand card shows {strip} points of {n}"
            );
            met.fanned += usize::from(strip < hand_size.x - 0.5);
        }
        let last = row.last().expect("a card");
        assert!(whole(app, last.0), "{at}: a row's last card shows whole");
    }

    let menus = entities::<With<MoveSpot>>(app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, (With<bevy::ui_widgets::Button>, Without<CardNode>)>();
    let buttons: Vec<Entity> = q.iter(app.world()).collect();
    for b in buttons {
        for (margin_entity, margin) in [(left_entity, left), (right_entity, right)] {
            if under(app, b, margin_entity) && !menus.iter().any(|&m| under(app, b, m)) {
                let r = rect(app, b);
                assert!(
                    inside(margin, r) && whole(app, b),
                    "{at}: a button at {r:?}, showing {:?}, isn't whole in its margin {margin:?}: \
                     {:?}",
                    visible(app, b),
                    texts_under(app, b)
                );
            }
        }
    }
    if let Some(end) = board_end_turn(app) {
        assert!(
            under(app, end, right_entity),
            "{at}: End turn is in the right margin"
        );
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        let texts: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
        let words = texts
            .into_iter()
            .find(|&t| under(app, t, end))
            .expect("End turn's words");
        let h = rect(app, words).height();
        assert!(h < 25.0, "{at}: End turn's words wrap, {h} tall");
        met.end_turn += 1;
    }
    check_banner_cards(app, shape);
}

/// What a walk of the margins met, by kind, while I decided.
#[derive(Default)]
struct Kinds {
    trays: usize,
    resolving: usize,
    put_backs: usize,
}

/// Walks `games` in a window of `shape`, checking the margins at every position.
fn walk_the_margins(shape: Shape, games: &[(&str, &str, u64)]) -> (Kinds, Met) {
    let mut kinds = Kinds::default();
    let mut met = Met::default();
    walk_in(shape, games, |app| {
        let board = play(app).session.board(false);
        check_margins(app, shape, &mut met);
        if board.my_decision {
            kinds.trays += usize::from(board.tray.is_some());
            kinds.resolving += usize::from(board.resolving.is_some());
            kinds.put_backs += usize::from(board.arrange.is_some());
        }
    });
    (kinds, met)
}

/// The margins fit windows from 16:10 down to 5:4, and a wide one: the same checks as at
/// 1280×800, with everything in them grown with the window as far as its width allows.
#[test]
fn the_margins_fit_every_window() {
    for shape in OTHER_SHAPES {
        let (kinds, met) = walk_the_margins(shape, &MORE_GAMES);
        assert!(
            kinds.trays > 0 && kinds.put_backs > 0,
            "{shape:?}: trays {}, put-backs {}",
            kinds.trays,
            kinds.put_backs
        );
        assert!(met.end_turn > 0, "{shape:?}: End turn never showed");
    }
}

/// Rulings R31 and R61: while the bot decides an effect, the banner holds only the card it is
/// resolving, at most one card, no window shows, and my hand holds only my hand.
#[test]
fn the_bots_effects_show_only_their_card() {
    let (mut trays, mut resolving) = (0, 0);
    let mut met = Met::default();
    walk(&MORE_GAMES, |app| {
        let board = play(app).session.board(false);
        if play(app).session.waiting() != Waiting::Bot
            || (board.tray.is_none() && board.resolving.is_none())
        {
            return;
        }
        let at = format!("move {}", serial(app));
        trays += usize::from(board.tray.is_some());
        resolving += usize::from(board.resolving.is_some());
        check_margins(app, SMALLEST, &mut met);
        assert!(board.popup.is_none(), "{at}: the bot's moment opens no window");
        assert!(entities::<With<PopUpWindow>>(app).is_empty(), "{at}: no window is drawn");
        let hand = one::<MyHand>(app);
        // A card's slot holds its words: its chips and its status symbols.
        let slots: Vec<Entity> = entities::<With<CardNode>>(app)
            .into_iter()
            .map(|c| app.world().get::<ChildOf>(c).expect("a slot").parent())
            .collect();
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        let all: Vec<(Entity, String)> =
            q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
        let words: Vec<String> = all
            .into_iter()
            .filter(|&(e, _)| under(app, e, hand) && !slots.iter().any(|&c| under(app, e, c)))
            .map(|(_, t)| t)
            .collect();
        assert!(
            words.iter().all(|w| w == "Your hand is empty."),
            "{at}: my hand says {words:?}"
        );
        // The banner shows the card resolving and no other card: not the tray.
        let held = banner_cards(app);
        let want: Vec<Option<Uid>> = board.resolving.iter().map(|b| b.uid).collect();
        assert!(held.len() <= 1, "{at}: {} cards in the banner", held.len());
        assert_eq!(
            held.iter().map(|c| c.1).collect::<Vec<_>>(),
            want,
            "{at}: the banner shows only the card resolving"
        );
    });
    assert!(resolving > 0, "the bot resolved effects {resolving} times");
    assert!(trays > 0, "the bot's effects showed a tray {trays} times");
}

/// Triggers a widget's `Activate`, as a click does, and runs the update that follows.
fn activate(app: &mut App, entity: Entity) {
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity });
    app.update();
}

/// The wheel over `entity`, as picking sends it, and the update that follows.
fn wheel(app: &mut App, entity: Entity, delta: Vec2) {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::input::mouse::MouseScrollUnit;
    use bevy::input::touch::TouchPhase;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerScroll};
    use bevy::picking::pointer::{Location, PointerId};
    let location = Location {
        target: NormalizedRenderTarget::None {
            width: 1280,
            height: 800,
        },
        position: Vec2::ZERO,
    };
    app.world_mut().trigger(PointerScroll {
        entity,
        pointer: Pointer::new(PointerId::Mouse, location),
        unit: MouseScrollUnit::Pixel,
        x: delta.x,
        y: delta.y,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        phase: TouchPhase::Moved,
    });
    app.update();
}

/// A game at a put-back of mine of four cards, the most any deck the engine plays puts back
/// (Cross Guild and Mr. 3 look at four): buggy_user for me against rocks. My picks are random,
/// except that I add nothing when an effect shows me four cards, so all four go back.
fn put_back_of_four(app: &App) -> Session {
    let db = app.world().resource::<optcg_app::Library>().db.clone();
    for seed in 1..300 {
        let setup = GameSetup {
            mine: deck(app, "buggy_user"),
            bots: deck(app, "rocks"),
            me: Seat::P0,
            first: First::Me,
            seed,
        };
        let mut s = Session::start(db.clone(), &setup, 0).expect("the decks start");
        let mut rng = Rng::new(seed);
        for _ in 0..1_500 {
            match s.waiting() {
                Waiting::Me => {
                    let board = s.board(false);
                    if board.arrange.as_ref().is_some_and(|a| a.cards.len() >= 4) {
                        return s;
                    }
                    let options = s.options();
                    let four = board.tray.as_ref().is_some_and(|t| t.cards.len() >= 4);
                    let done = options.iter().find(|o| o.label == "Done choosing");
                    let pick = match done {
                        Some(o) if four => o.index,
                        _ => {
                            let n = u32::try_from(options.len()).expect("few options");
                            rng.below(n) as usize
                        }
                    };
                    s.choose(s.serial(), pick).expect("an offered option plays");
                }
                Waiting::Bot => {
                    s.bot_move();
                }
                Waiting::Over(_) => break,
            }
        }
    }
    panic!("no game of 300 reached a put-back of four cards");
}

/// Cuts the table's room to `width` by `height` points, which the board keeps across redraws, so
/// the window's cards wrap and scroll.
fn cut_table(app: &mut App, width: f32, height: f32) {
    let margin = one::<LeftMargin>(app);
    let table = app.world().get::<ChildOf>(margin).expect("placed").parent();
    let mut node = app.world_mut().get_mut::<Node>(table).expect("a node");
    node.max_width = px(width);
    node.max_height = px(height);
    updates(app, 3);
}

/// The game of `put_back_of_four`, resumed in `app`, drawn.
fn put_in_put_back_of_four(app: &mut App, probe: &Session) {
    let setup = setup(app, First::Me, 1);
    send(app, UiCommand::Start(setup));
    updates(app, 2);
    play_mut(app).session = Session::resume(
        app.world().resource::<optcg_app::Library>().db.clone(),
        probe.playtest().clone(),
    )
    .expect("the game resumes");
    play_mut(app).dirty = true;
    updates(app, 3);
}

/// The window's put-back keeps its scroll across a redraw: with the table cut short and narrow, a
/// put-back of four wraps to two rows and scrolls, and scrolled to its end it still shows its last
/// card whole after the board is drawn again.
#[test]
fn a_put_back_in_the_window_keeps_its_scroll_across_redraws() {
    let dir = TempDir::new("window-put-back-scroll");
    let probe = layout_app(&dir.0);
    let session = put_back_of_four(&probe);
    let mut app = layout_app(&dir.0);
    app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    put_in_put_back_of_four(&mut app, &session);
    cut_table(&mut app, 560.0, 560.0);
    let list = one::<PopUpCards>(&mut app);
    assert!(!fits(&app, list), "the cards need more room than there is");
    let at_end = |app: &mut App| {
        let inner = rect_of::<PopUpCards>(app);
        let last = *put_back_slots(app).last().expect("cards");
        let card = rect(app, last.0);
        whole(app, last.0) && inside(inner, card)
    };
    assert!(!at_end(&mut app), "the last card is out of view before scrolling");
    let first = put_back_slots(&mut app)[0].0;
    wheel(&mut app, first, Vec2::new(0.0, -10_000.0));
    updates(&mut app, 2);
    assert!(at_end(&mut app), "scrolled to the end, the last card shows");
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    assert!(at_end(&mut app), "and still does after a redraw");
}

/// A put-back shows every card whole without scrolling, large, with its button, in each window
/// from 1280×800 to 1280×1024 and wide. The decks put back four cards at most; the window also
/// keeps room for a fifth.
#[test]
fn a_put_back_shows_every_card() {
    let dir = TempDir::new("put-back-four");
    let probe = layout_app(&dir.0);
    let session = put_back_of_four(&probe);
    for shape in std::iter::once(SMALLEST).chain(OTHER_SHAPES) {
        let mut app = layout_app_sized(&dir.0, shape.0);
        put_in_put_back_of_four(&mut app, &session);
        let board = play(&app).session.board(false);
        let n = board.me.hand.len();
        let at = format!(
            "{:?}, {n} cards in hand, {:?} resolving",
            shape.0,
            board.resolving.as_ref().map(|b| &b.name)
        );
        let put_back: Vec<Uid> = board
            .arrange
            .iter()
            .flat_map(|a| &a.cards)
            .filter_map(|b| b.uid)
            .collect();
        assert_eq!(put_back.len(), 4, "{at}: a put-back of four");
        let window = rect_of::<PopUpWindow>(&mut app);
        assert!(inside(shape.rect(), window), "{at}: the window {window:?} is in the window");
        let slots = put_back_slots(&mut app);
        let want = Vec2::new(POPUP_CARD.0, POPUP_CARD.1) * shape.scale();
        let mut cards = Vec::new();
        for &uid in &put_back {
            let c = slots.iter().find(|c| c.1 == uid).expect("in the window");
            let r = rect(&app, c.0);
            assert!(
                whole(&app, c.0) && inside(window, r),
                "{at}: card {uid} shows {:?} of {r:?}",
                visible(&app, c.0)
            );
            assert!(near(r.size(), want), "{at}: a card is {:?}, want {want:?}", r.size());
            cards.push(r);
        }
        let button = one::<PutBackButton>(&mut app);
        let r = rect(&app, button);
        assert!(
            whole(&app, button) && inside(window, r),
            "{at}: the button shows {:?} of {r:?}",
            visible(&app, button)
        );
        check_margins(&mut app, shape, &mut Met::default());

        // Room for a fifth card: the last row has room beside its card, or the list has room for
        // one more row.
        let last = *cards.last().expect("cards");
        let list = rect_of::<PopUpCards>(&mut app);
        let gap = cards[1].min.x - cards[0].max.x;
        let beside = last.max.x + gap + last.width() <= list.max.x + 0.5;
        let spare = list.max.y - last.max.y;
        let row = last.height() + gap;
        assert!(
            beside || spare >= row - 0.5,
            "{at}: room for a fifth card: {spare} spare, a row takes {row}"
        );
    }
}

/// Ruling R55: the banner's words, each line of them, and its row of buttons are centered in it,
/// with or without a step, a battle line or buttons.
#[test]
fn the_banners_words_are_centered() {
    let (mut checked, mut with_buttons, mut with_battle) = (0, 0, 0);
    walk(&GAMES, |app| {
        let at = format!("move {}", serial(app));
        let banner_entity = one::<Banner>(app);
        let banner = rect(app, banner_entity);
        let words = one::<PromptLines>(app);
        assert!(under(app, words, banner_entity), "{at}: the words are in the banner");
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        let lines: Vec<Entity> = q
            .iter(app.world())
            .map(|(e, _)| e)
            .filter(|&e| under(app, e, words))
            .collect();
        assert!(!lines.is_empty(), "{at}: the banner has words");
        for line in lines {
            let r = rect(app, line);
            assert!(
                (r.center().x - banner.center().x).abs() <= 2.0,
                "{at}: the line {:?} at {r:?} is centered in the banner {banner:?}",
                texts_under(app, line)
            );
        }
        if let Some(&row) = entities::<With<optcg_app::PromptButtons>>(app).first() {
            let r = rect(app, row);
            assert!(
                (r.center().x - banner.center().x).abs() <= 2.0,
                "{at}: the buttons {r:?} are centered in the banner {banner:?}"
            );
            with_buttons += 1;
        }
        with_battle += usize::from(play(app).session.board(false).battle.is_some());
        checked += 1;
    });
    assert!(checked >= 200, "{checked} positions checked");
    assert!(with_buttons > 0, "buttons showed in the banner");
    assert!(with_battle > 0, "a battle line showed in the banner");
}

fn children_of(app: &App, entity: Entity) -> Vec<Entity> {
    app.world()
        .get::<Children>(entity)
        .map(|c| c.iter().collect())
        .unwrap_or_default()
}

/// Rulings R34 and R61: at an effect step of mine on the table, which opens no window, my card
/// resolving is the banner's first card, at `BANNER_CARD` grown by the row scale, left of the
/// words and not in my hand. Stussy's [On Play] stops one of the bot's Characters, so the step
/// picks among cards on the mats. At game over no card resolving shows.
#[test]
fn the_resolving_card_leads_the_banner() {
    let dir = TempDir::new("resolving-banner");
    let mut app = built(&dir.0, |_| {}, |s| s);
    put_in_position_of(&mut app, ["OP09-042", "OP17-039"], |s| {
        s.hand(Seat::P0, &["OP17-054"])
            .field(Seat::P1, &[FILLER])
            .don(Seat::P0, 10, 0, 0)
    });
    let stussy = {
        let board = play(&app).session.board(false);
        board.me.hand[0].uid.expect("Stussy in my hand")
    };
    let options = play(&app).session.options();
    let deploy = options
        .iter()
        .find(|o| o.card == Some(stussy) && o.label.starts_with("Play"))
        .unwrap_or_else(|| panic!("Stussy can be played: {options:?}"));
    let (now, index) = (serial(&app), deploy.index);
    send(&mut app, UiCommand::Choose { serial: now, index });
    updates(&mut app, 3);

    let board = play(&app).session.board(false);
    assert!(board.my_decision && board.step.is_some(), "an effect step of mine");
    assert!(board.popup.is_none(), "and no window moment");
    assert_eq!(entities::<With<PopUpWindow>>(&mut app).len(), 0);
    let uid = board.resolving.as_ref().and_then(|b| b.uid).expect("Stussy is resolving");
    let cards = banner_cards(&mut app);
    assert_eq!(cards.first().map(|c| c.1), Some(Some(uid)), "the first card is the one resolving");
    assert_eq!(cards.iter().filter(|c| c.1 == Some(uid)).count(), 1, "once");
    let banner = rect_of::<Banner>(&mut app);
    let first = cards[0].3;
    assert!(
        near(first.size(), Vec2::new(BANNER_CARD.0, BANNER_CARD.1)),
        "the card is {first:?}"
    );
    assert!(inside(banner, first), "the card {first:?} is inside the banner {banner:?}");
    let words = rect_of::<StepText>(&mut app);
    assert!(first.max.x <= words.min.x + 0.5, "the card {first:?} is left of the words {words:?}");
    let hand = one::<MyHand>(&mut app);
    assert_eq!(
        cards_under(&mut app, hand).iter().filter(|c| c.1 == Some(uid)).count(),
        board.me.hand.iter().filter(|b| b.uid == Some(uid)).count(),
        "and not in my hand"
    );
    check_margins(&mut app, SMALLEST, &mut Met::default());

    // Conceding mid-effect ends the game with a card still resolving: none shows.
    send(&mut app, UiCommand::Concede);
    updates(&mut app, 2);
    assert!(matches!(play(&app).session.waiting(), Waiting::Over(_)));
    assert!(
        play(&app).session.board(false).resolving.is_some(),
        "the effect never ended"
    );
    assert!(banner_cards(&mut app).is_empty(), "at game over no card resolving shows");

    // The walked games meet it too, among their window moments and reveals.
    let mut mine = 0;
    walk(&MORE_GAMES, |app| {
        let board = play(app).session.board(false);
        let Some(uid) = board.resolving.as_ref().and_then(|b| b.uid) else {
            return;
        };
        if !board.my_decision {
            return;
        }
        let cards = banner_cards(app);
        assert_eq!(cards.first().map(|c| c.1), Some(Some(uid)), "move {}", serial(app));
        mine += 1;
    });
    assert!(mine > 0, "a card of mine resolved in the walked games");
}

/// The box a card on a mat takes, turned when it lies sideways.
fn mat_box(app: &mut App, uid: Uid) -> Rect {
    let zones = entities::<With<Zone>>(app);
    let mut q = app.world_mut().query::<(Entity, &CardNode, &UiTransform)>();
    let found: Vec<(Entity, bool)> = q
        .iter(app.world())
        .filter(|(_, c, _)| c.uid == Some(uid))
        .map(|(e, _, t)| (e, t.rotation != Rot2::IDENTITY))
        .collect();
    let (card, turned) = found
        .into_iter()
        .find(|&(e, _)| zones.iter().any(|&z| under(app, e, z)))
        .expect("the card is on a mat");
    let r = rect(app, card);
    if turned {
        Rect::from_center_size(r.center(), Vec2::new(r.height(), r.width()))
    } else {
        r
    }
}

/// Where a laid-out node's middle line starts and ends, after its rotation.
fn ends(app: &App, entity: Entity) -> (Vec2, Vec2) {
    let node = app.world().get::<ComputedNode>(entity).expect("laid out");
    let at = app
        .world()
        .get::<bevy::ui::UiGlobalTransform>(entity)
        .expect("placed");
    let half = node.size().x / 2.0;
    (
        at.transform_point2(Vec2::new(-half, 0.0)),
        at.transform_point2(Vec2::new(half, 0.0)),
    )
}

/// Ruling R36: while an attack is declared, one arrow runs from the attacking card to the
/// attacked card, in the attacker's side color and see-through, never in the way of a click.
/// With no attack declared there is none. It follows the cards in any window.
#[test]
fn an_arrow_joins_attacker_and_target() {
    let (mut mine, mut bots, mut none) = (0, 0, 0);
    for shape in [SMALLEST, OTHER_SHAPES[2]] {
        walk_in(shape, &GAMES, |app| {
            let at = format!("{:?} move {}", shape.0, serial(app));
            let board = play(app).session.board(false);
            let arrows = entities::<With<AttackArrow>>(app);
            let Some((attacker, defender)) = board
                .battle
                .as_ref()
                .and_then(|b| Some((b.attacker, b.defender?)))
            else {
                assert!(arrows.is_empty(), "{at}: no arrow without an attack");
                none += 1;
                return;
            };
            assert_eq!(arrows.len(), 1, "{at}: one arrow");
            let arrow = arrows[0];
            let (from, to) = ends(app, arrow);
            let (a, d) = (mat_box(app, attacker), mat_box(app, defender));
            assert!(
                a.contains(from),
                "{at}: the arrow starts at {from} on {a:?}"
            );
            assert!(d.contains(to), "{at}: the arrow ends at {to} on {d:?}");
            let side = if board.my_turn {
                mine += 1;
                optcg_app::style::MINE
            } else {
                bots += 1;
                optcg_app::style::BOTS
            };
            let line = children_of(app, arrow)[0];
            assert!(
                rect(app, line).height() >= 6.0 * shape.scale() - 0.5,
                "{at}: a thick line"
            );
            let color = app
                .world()
                .get::<BackgroundColor>(line)
                .expect("a fill")
                .0
                .to_srgba();
            let want = side.to_srgba();
            assert!(
                color.alpha < 1.0
                    && (color.red, color.green, color.blue) == (want.red, want.green, want.blue),
                "{at}: {color:?} is the attacker's side color, see-through"
            );
            let mut parts = vec![arrow];
            let mut i = 0;
            while i < parts.len() {
                parts.extend(children_of(app, parts[i]));
                i += 1;
            }
            for part in parts {
                let pickable = app.world().get::<bevy::picking::Pickable>(part);
                assert!(
                    pickable.is_some_and(|p| !p.should_block_lower && !p.is_hoverable),
                    "{at}: the arrow never takes a click"
                );
            }
        });
    }
    assert!(mine > 0, "an attack of mine came up");
    assert!(bots > 0, "an attack of the bot's came up");
    assert!(none > 0);
}

/// Before Task 10 a status symbol was 17 points across.
const BADGE_BEFORE: f32 = 17.0;

/// One position: each card's status symbols sit side by side in the middle of its picture, of
/// the part that shows for a hand card under the next one, at least half as big again as before,
/// and never over its power or its counter. Returns the cards checked and the hand cards fanned
/// so far that the middle of what shows is more than the check's leeway from the card's middle.
fn symbols_in_the_middle(app: &mut App) -> (usize, usize) {
    let (mut checked, mut fanned) = (0, 0);
    let at = format!("move {}", serial(app));
    let rows = hand_rows(app);
    let badges = entities::<With<StatusBadge>>(app);
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let texts: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
    for card in entities::<With<CardNode>>(app) {
        let slot = app.world().get::<ChildOf>(card).expect("a slot").parent();
        let on: Vec<Rect> = badges
            .iter()
            .filter(|&&b| under(app, b, slot))
            .map(|&b| rect(app, b))
            .collect();
        if on.is_empty() {
            continue;
        }
        let r = rect(app, card);
        let mut shown = r;
        let next = rows.iter().find_map(|row| {
            let i = row.iter().position(|c| c.0 == card)?;
            row.get(i + 1)
        });
        if let Some(next) = next {
            shown.max.x = shown.max.x.min(next.3.min.x);
            fanned += usize::from(shown.width() < r.width() - 2.0 * (LEEWAY + 1.0));
        }
        let group = on.iter().fold(on[0], |all, b| all.union(*b));
        assert!(
            (group.center() - shown.center()).abs().max_element() <= LEEWAY,
            "{at}: the symbols {group:?} sit in the middle of {shown:?}"
        );
        for b in &on {
            assert!(
                b.width().min(b.height()) >= BADGE_BEFORE * 1.5 - 0.5,
                "{at}: a symbol {b:?}"
            );
        }
        for (text, words) in &texts {
            // The power, and the counter: "+1000".
            let numbers = words.trim_start_matches('+').parse::<i32>().is_ok();
            if !numbers || !under(app, *text, card) {
                continue;
            }
            let chip = rect(
                app,
                app.world().get::<ChildOf>(*text).expect("a chip").parent(),
            );
            for b in &on {
                assert!(
                    !overlap(chip, *b),
                    "{at}: a symbol {b:?} covers {words:?} {chip:?}"
                );
            }
        }
        checked += 1;
    }
    (checked, fanned)
}

/// How far a card's symbols may sit from the middle of what shows of it, in points: half the room
/// between hand cards, and a point for layout's rounding.
const LEEWAY: f32 = HAND_GAP / 2.0 + 1.0;

/// Ruling R38: a card's status symbols sit side by side in the middle of its picture, of the part
/// that shows for a hand card under the next one, at least half as big again as before, and
/// never over its power or its counter.
#[test]
fn status_symbols_sit_in_the_middle() {
    let mut checked = 0;
    walk(&MORE_GAMES, |app| checked += symbols_in_the_middle(app).0);
    assert!(checked > 0, "symbols showed");

    // Sixteen cards in my hand, every other one a [Blocker], fan out well past the leeway.
    let dir = TempDir::new("symbols-fanned");
    let hand: Vec<&str> = (0..16).map(|i| [BLOCKER, FILLER][i % 2]).collect();
    let mut app = built(&dir.0, |_| {}, |s| s.hand(Seat::P0, &hand));
    let (_, fanned) = symbols_in_the_middle(&mut app);
    assert!(
        fanned > 0,
        "a hand card fanned well past the leeway showed symbols"
    );
}

/// Ruling R40: at 1280×800, every DON!! card of a cost area is at least 76 points tall, with the
/// active and rested counts in words beside them; the DON!! attached to a card peek out at least
/// 20 points, under it on my mat and over it on the bot's, which faces me; and their count is no
/// smaller than the card's power.
#[test]
fn don_cards_are_bigger() {
    let (mut cost, mut rested, mut attached) = (0, 0, [0, 0]);
    walk(&GAMES, |app| {
        let at = format!("move {}", serial(app));
        let board = play(app).session.board(false);
        for don in entities::<With<CostDon>>(app) {
            let h = rect(app, don).height();
            assert!(h >= 76.0 - 0.5, "{at}: a cost-area DON!! {h} tall");
            cost += 1;
            rested += usize::from(app.world().get::<CostDon>(don).is_some_and(|d| d.rested));
        }
        let mut q = app.world_mut().query::<(Entity, &Text, &TextFont)>();
        let texts: Vec<(Entity, String, f32)> = q
            .iter(app.world())
            .map(|(e, t, f)| {
                let size = match f.font_size {
                    bevy::text::FontSize::Px(p) => p,
                    _ => 0.0,
                };
                (e, t.0.clone(), size)
            })
            .collect();
        let mut q = app.world_mut().query::<(Entity, &Zone)>();
        let zones: Vec<(Entity, Zone)> = q.iter(app.world()).map(|(e, z)| (e, *z)).collect();
        for (whose, side) in [(Whose::Mine, &board.me), (Whose::Bots, &board.opp)] {
            let area = zones
                .iter()
                .find(|(_, z)| z.whose == whose && z.name == ZoneName::CostArea)
                .map(|&(e, _)| e)
                .expect("a cost area");
            if side.don_active + side.don_rested == 0 {
                continue;
            }
            let words = format!("{} active · {} rested", side.don_active, side.don_rested);
            let said = texts
                .iter()
                .find(|(e, t, _)| *t == words && under(app, *e, area));
            assert!(
                said.is_some_and(|&(_, _, size)| size >= optcg_app::style::SMALL),
                "{at}: {whose:?}'s cost area says {words:?}"
            );
        }
        for strip in entities::<With<AttachedDon>>(app) {
            let slot = app.world().get::<ChildOf>(strip).expect("a slot").parent();
            let card = children_of(app, slot)
                .into_iter()
                .find(|&e| app.world().get::<CardNode>(e).is_some())
                .expect("the card the DON!! are under");
            let whose = zones
                .iter()
                .find(|(z, _)| under(app, slot, *z))
                .map(|(_, z)| z.whose)
                .expect("on a mat");
            let uid = app
                .world()
                .get::<CardNode>(card)
                .and_then(|c| c.uid)
                .expect("a uid");
            let r = mat_box(app, uid);
            let tucked: Vec<Rect> = children_of(app, strip)
                .iter()
                .map(|&t| rect(app, t))
                .collect();
            let peek = match whose {
                Whose::Mine => tucked.iter().map(|t| t.max.y).fold(f32::MIN, f32::max) - r.max.y,
                Whose::Bots => r.min.y - tucked.iter().map(|t| t.min.y).fold(f32::MAX, f32::min),
            };
            // Ruling R40's 20 points, with both panels closed.
            assert!(
                peek >= 20.0 - 0.5,
                "{at}: {whose:?}'s DON!! peek out {peek}, want 20 under a card {r:?}"
            );
            let font = |pick: &dyn Fn(&str) -> bool| {
                texts
                    .iter()
                    .find(|(e, t, _)| pick(t) && under(app, *e, slot))
                    .map(|&(_, _, size)| size)
            };
            let count = font(&|t: &str| t.starts_with('×')).expect("the count");
            let power = font(&|t: &str| t.parse::<i32>().is_ok()).expect("the power");
            assert!(
                count >= power,
                "{at}: the count is {count}, the power {power}"
            );
            attached[usize::from(whose == Whose::Bots)] += 1;
        }
    });
    assert!(
        cost > 0 && rested > 0,
        "cost-area DON!! {cost}, rested {rested}"
    );
    assert!(
        attached[0] > 0 && attached[1] > 0,
        "attached DON!! on my side and the bot's: {attached:?}"
    );
}

/// The put-back cards as drawn in the pop-up window, row by row and left to right: each card's box,
/// its uid and its slot's place.
fn put_back_slots(app: &mut App) -> Vec<(Entity, Uid, Rect)> {
    let window = one::<PopUpWindow>(app);
    let mut q = app.world_mut().query::<(Entity, &PutBackCard)>();
    let cards: Vec<(Entity, Uid)> = q.iter(app.world()).map(|(e, c)| (e, c.0)).collect();
    let mut row: Vec<(Entity, Uid, Rect)> = cards
        .into_iter()
        .map(|(e, uid)| {
            let slot = app.world().get::<ChildOf>(e).expect("a slot").parent();
            (e, uid, rect(app, slot))
        })
        .inspect(|&(e, ..)| {
            assert!(under(app, e, window), "a put-back card lies in the pop-up window");
        })
        .collect();
    row.sort_by(|a, b| {
        (a.2.center().y.round(), a.2.min.x)
            .partial_cmp(&(b.2.center().y.round(), b.2.min.x))
            .expect("placed")
    });
    row
}

/// Where the pointer is at `at`, in points, in the 1280×800 window.
fn location(at: Vec2) -> bevy::picking::pointer::Location {
    bevy::picking::pointer::Location {
        target: bevy::camera::NormalizedRenderTarget::None {
            width: 1280,
            height: 800,
        },
        position: at,
    }
}

/// A pointer at `at`, as picking reports it.
fn pointer_at(at: Vec2) -> bevy::picking::events::Pointer {
    bevy::picking::events::Pointer::new(bevy::picking::pointer::PointerId::Mouse, location(at))
}

/// Rulings R35 and R52: while a put-back card is dragged, the cards reorder as the pointer crosses
/// the middle of a neighbor, before the drag ends, along a row and from one row to the next;
/// letting go keeps the order shown, and "Put on bottom" (or "Put on top") sends it.
#[test]
fn put_back_reorders_while_dragging() {
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{PointerDrag, PointerDragEnd, PointerDragStart};
    use bevy::picking::pointer::PointerButton;
    let dir = TempDir::new("drag-live");
    let mut app = layout_app(&dir.0);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).session = put_back_session(&app);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    // The window is cut to a width that holds three cards, so the put-back takes two rows.
    cut_table(&mut app, 560.0, 800.0);
    let now = serial(&app);
    let view = play(&app).session.board(false).arrange.expect("a put-back");
    let row = put_back_slots(&mut app);
    let engine: Vec<Uid> = row.iter().map(|c| c.1).collect();
    assert_eq!(
        engine,
        view.cards.iter().filter_map(|b| b.uid).collect::<Vec<_>>(),
        "the row starts in the engine's order"
    );
    let (dragged, start) = (row[0].0, row[0].2.center());
    let hit = || HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
    app.world_mut().trigger(PointerDragStart {
        entity: dragged,
        pointer: pointer_at(start),
        button: PointerButton::Primary,
        hit: hit(),
    });
    app.update();
    let drag_to = |app: &mut App, at: Vec2| {
        app.world_mut().trigger(PointerDrag {
            entity: dragged,
            pointer: pointer_at(at),
            button: PointerButton::Primary,
            distance: at - start,
            delta: Vec2::ZERO,
        });
        updates(app, 2);
    };
    let order = |app: &mut App| put_back_slots(app).iter().map(|c| c.1).collect::<Vec<_>>();
    // The next card, in the same row or the next one.
    let neighbor = row[1].2.center();
    let past = neighbor + Vec2::new(4.0, 0.0);
    drag_to(&mut app, neighbor - Vec2::new(4.0, 0.0));
    assert_eq!(
        order(&mut app),
        engine,
        "short of the neighbor's middle, nothing moves"
    );
    drag_to(&mut app, past);
    let mut want = engine.clone();
    want.swap(0, 1);
    assert_eq!(
        order(&mut app),
        want,
        "past it, the cards change places while I drag"
    );
    let card = rect(&app, dragged);
    assert!(
        card.contains(past),
        "the dragged card stays under the pointer: {card:?}"
    );
    assert_eq!(serial(&app), now, "dragging plays nothing");

    app.world_mut().trigger(PointerDragEnd {
        entity: dragged,
        pointer: pointer_at(past),
        button: PointerButton::Primary,
        distance: past - start,
    });
    updates(&mut app, 3);
    assert_eq!(order(&mut app), want, "letting go keeps the order shown");
    assert_eq!(play(&app).put_back_order(&view), want);

    // From the first row to the second: the first card dragged past the middle of the last card,
    // in the row under it, goes last.
    let row = put_back_slots(&mut app);
    let (first, last) = (row[0].2.center(), row[row.len() - 1].2.center());
    assert!(
        last.y > first.y + 1.0,
        "the put-back takes two rows: {row:?}"
    );
    let dragged = row[0].0;
    app.world_mut().trigger(PointerDragStart {
        entity: dragged,
        pointer: pointer_at(first),
        button: PointerButton::Primary,
        hit: hit(),
    });
    app.update();
    let to = last + Vec2::new(4.0, 0.0);
    app.world_mut().trigger(PointerDrag {
        entity: dragged,
        pointer: pointer_at(to),
        button: PointerButton::Primary,
        distance: to - first,
        delta: Vec2::ZERO,
    });
    updates(&mut app, 2);
    let mut across = want.clone();
    let moved = across.remove(0);
    across.push(moved);
    assert_eq!(
        order(&mut app),
        across,
        "past the last card's middle, the first card goes last while I drag"
    );
    let card = rect(&app, dragged);
    assert!(
        card.contains(to),
        "the dragged card stays under the pointer: {card:?}"
    );
    app.world_mut().trigger(PointerDragEnd {
        entity: dragged,
        pointer: pointer_at(to),
        button: PointerButton::Primary,
        distance: to - first,
    });
    updates(&mut app, 3);
    assert_eq!(order(&mut app), across, "letting go keeps the order");
    assert_eq!(play(&app).put_back_order(&view), across);
    let want = across;

    let button = entities::<With<PutBackButton>>(&mut app)[0];
    activate(&mut app, button);
    assert!(
        play(&app).session.board(false).arrange.is_none(),
        "every card is placed"
    );
    let deck: Vec<Uid> = play(&app)
        .session
        .board(true)
        .hidden
        .expect("show-everything lists my deck")
        .my_deck
        .iter()
        .filter_map(|c| c.uid)
        .collect();
    let placed = if view.to_bottom {
        &deck[deck.len() - want.len()..]
    } else {
        &deck[..want.len()]
    };
    assert_eq!(placed, want, "my deck ends in the order shown");
}

/// What `entity` covers on screen: its rectangle, turned when it lies sideways.
fn turned(app: &App, entity: Entity) -> Rect {
    let r = rect(app, entity);
    let sideways = app
        .world()
        .get::<UiTransform>(entity)
        .is_some_and(|t| t.rotation != Rot2::IDENTITY);
    if sideways {
        Rect::from_center_size(r.center(), Vec2::new(r.height(), r.width()))
    } else {
        r
    }
}

/// A box's sides, shorter first, so an upright card and a sideways one compare.
fn sides(r: Rect) -> Vec2 {
    Vec2::new(r.width().min(r.height()), r.width().max(r.height()))
}

/// The zone of `whose` named `name`.
fn zone_of(app: &mut App, whose: Whose, name: ZoneName) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Zone)>();
    q.iter(app.world())
        .find(|(_, z)| z.whose == whose && z.name == name)
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("{whose:?}'s {name:?} is drawn"))
}

fn zone_rect(app: &mut App, whose: Whose, name: ZoneName) -> Rect {
    let zone = zone_of(app, whose, name);
    rect(app, zone)
}

/// The entities with `C` under `root`.
fn under_of<C: Component>(app: &mut App, root: Entity) -> Vec<Entity> {
    entities::<With<C>>(app)
        .into_iter()
        .filter(|&e| under(app, e, root))
        .collect()
}

/// The order boxes are drawn in: a box drawn later covers one drawn before it.
fn drawn_at(app: &App, entity: Entity) -> u32 {
    app.world()
        .get::<bevy::ui::ComputedStackIndex>(entity)
        .expect("stacked")
        .0
}

/// How much of each box shows, across (`down` false) or down: the longest stretch of it that no
/// box drawn over it covers.
fn strips(app: &App, boxes: &[Entity], down: bool) -> Vec<f32> {
    let laid: Vec<(Rect, u32)> = boxes
        .iter()
        .map(|&e| (turned(app, e), drawn_at(app, e)))
        .collect();
    let span = |r: Rect| {
        if down {
            (r.min.y, r.max.y)
        } else {
            (r.min.x, r.max.x)
        }
    };
    laid.iter()
        .map(|&(r, z)| {
            let (lo, hi) = span(r);
            let mut over: Vec<(f32, f32)> = laid
                .iter()
                .filter(|&&(o, oz)| oz > z && overlap(o, r))
                .map(|&(o, _)| span(o))
                .collect();
            over.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut best, mut at) = (0.0_f32, lo);
            for (a, b) in over {
                best = best.max(a.min(hi) - at);
                at = at.max(b);
            }
            best.max(hi - at)
        })
        .collect()
}

/// Thousand Sunny, a Stage, and Gloriosa, a [Blocker] of the rocks deck.
const STAGE: &str = "EB02-009";
const BLOCKER: &str = "OP17-046";

/// A board at 1280×800 at my Main Phase in a position `build` sets up, with `more` added to the
/// app first.
fn built(
    dir: &std::path::Path,
    more: impl FnOnce(&mut App),
    build: impl FnOnce(Scenario) -> Scenario,
) -> App {
    built_in(dir, SMALLEST, more, build)
}

/// `built` in a window of `shape`.
fn built_in(
    dir: &std::path::Path,
    shape: Shape,
    more: impl FnOnce(&mut App),
    build: impl FnOnce(Scenario) -> Scenario,
) -> App {
    let mut app = layout_app_sized(dir, shape.0);
    more(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    put_in_position(&mut app, build);
    app
}

/// The mat card's size at 1280×800 (rulings R51, R55 and R57), as measured with both panels
/// closed: five Characters lying sideways and the Life column fit between the margins, each at
/// least `MARGIN_MIN` wide, and the two mats fill the window's height.
const MAT_CARD: Vec2 = Vec2::new(75.0, 104.0);
/// R51's floor: no mat card is smaller.
const LARGE_MAT_CARD: Vec2 = Vec2::new(74.0, 102.0);
const LEAST_MAT_CARD: Vec2 = LARGE_MAT_CARD;
/// The most room between a mat and the banner at 1280×800 (ruling R55).
const MATS_GAP: f32 = 8.0;

/// Ruling R51: at 1280×800 every card on the mats is one size, `MAT_CARD`: the Characters, the
/// Leader, the Stage, the cost-area DON!!, the Deck, the Trash's top card and the Life cards
/// (sideways). The two mats fill the table's height, top to bottom, with the banner between them
/// and at most `MATS_GAP` between a mat and the banner.
#[test]
fn mat_cards_fill_the_height() {
    let mut seen = [0usize; 7];
    walk(&GAMES, |app| {
        let at = format!("move {}", serial(app));
        let menus = entities::<With<MoveSpot>>(app);
        let mut cards: Vec<(usize, Entity)> = Vec::new();
        for whose in [Whose::Mine, Whose::Bots] {
            for (kind, name) in [
                (0, ZoneName::Characters),
                (1, ZoneName::Leader),
                (2, ZoneName::Stage),
                (5, ZoneName::Trash),
            ] {
                let zone = zone_of(app, whose, name);
                for c in under_of::<CardNode>(app, zone) {
                    if !menus.iter().any(|&m| under(app, c, m)) {
                        cards.push((kind, c));
                    }
                }
            }
            let area = zone_of(app, whose, ZoneName::CostArea);
            cards.extend(under_of::<CostDon>(app, area).into_iter().map(|c| (3, c)));
            let deck = zone_of(app, whose, ZoneName::Deck);
            cards.extend(under_of::<DeckPile>(app, deck).into_iter().map(|c| (4, c)));
            let life = zone_of(app, whose, ZoneName::Life);
            cards.extend(under_of::<LifeCard>(app, life).into_iter().map(|c| (6, c)));
        }
        const KINDS: [&str; 7] = [
            "a Character",
            "a Leader",
            "a Stage",
            "a cost-area DON!!",
            "a Deck",
            "a Trash's top card",
            "a Life card",
        ];
        for &(kind, c) in &cards {
            let s = sides(turned(app, c));
            assert!(
                near(s, MAT_CARD),
                "{at}: {} is {s:?}, want {MAT_CARD:?}",
                KINDS[kind]
            );
            assert!(
                s.x >= LEAST_MAT_CARD.x - 0.5 && s.y >= LEAST_MAT_CARD.y - 0.5,
                "{at}: {} is {s:?}",
                KINDS[kind]
            );
            seen[kind] += 1;
        }
        let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
        let table = table_rect(app);
        let banner = rect_of::<Banner>(app);
        for gap in [banner.min.y - bots.max.y, mine.min.y - banner.max.y] {
            assert!(
                (0.0..=MATS_GAP + 0.5).contains(&gap),
                "{at}: the gap between a mat and the banner is {gap}"
            );
        }
        assert!(
            bots.min.y - table.min.y <= 4.0 && table.max.y - mine.max.y <= 4.0,
            "{at}: the mats {bots:?} {mine:?} fill the table's height {table:?}"
        );
    });
    // The walked decks play no Stage, so a built position puts one on each mat.
    let dir = TempDir::new("mat-stage");
    let mut app = built(
        &dir.0,
        |_| {},
        |s| {
            s.field(Seat::P0, &[STAGE, FILLER])
                .field(Seat::P1, &[STAGE, FILLER])
        },
    );
    for whose in [Whose::Mine, Whose::Bots] {
        let stage = zone_of(&mut app, whose, ZoneName::Stage);
        let stage = under_of::<CardNode>(&mut app, stage);
        assert_eq!(stage.len(), 1, "{whose:?}'s Stage is drawn");
        let s = sides(turned(&app, stage[0]));
        assert!(near(s, MAT_CARD), "{whose:?}'s Stage is {s:?}");
        seen[2] += 1;
    }
    assert!(
        seen.iter().all(|&n| n > 0),
        "every kind of mat card came up: {seen:?}"
    );
}

/// Rulings R55 and R50 as amended by the navy table, at one position: the left margin left of
/// both mats, the bot's mat over mine. My mat has, from the center out, the Characters, the Leader
/// row and the DON!! row. The Leader row holds the Leader, the Stage right of it, then the Deck,
/// and nothing left of the Leader. The DON!! row holds the DON!! deck at the Life end, the Cost
/// area past it, then the Trash at the far end. Life is on the left, in the first two rows. The
/// bot's mat is mine turned around.
#[test]
fn the_table_is_laid_out_as_mats() {
    let dir = TempDir::new("layout-mats");
    let mut app = layout_app(&dir.0);
    let setup = setup(&app, First::Me, 5);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).speed = BotSpeed::Step;
    let mut rng = Rng::new(3);
    while serial(&app) < 20 {
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
    }
    updates(&mut app, 2);
    let (bots, mine) = (mat(&mut app, Whose::Bots), mat(&mut app, Whose::Mine));
    assert!(
        bots.max.y <= mine.min.y + 0.5,
        "top to bottom: the bot's mat {bots:?}, then mine {mine:?}"
    );
    use ZoneName::*;
    for whose in [Whose::Mine, Whose::Bots] {
        let z = |app: &mut App, name| zone_rect(app, whose, name);
        let [chars, life, leader, stage, deck, don_deck, cost, trash] = [
            Characters, Life, Leader, Stage, Deck, DonDeck, CostArea, Trash,
        ]
        .map(|name| z(&mut app, name));
        // Turned around, the bot's mat runs the other way both down and across.
        let (down, across) = match whose {
            Whose::Mine => (1.0, 1.0),
            Whose::Bots => (-1.0, -1.0),
        };
        let before_down = |a: Rect, b: Rect| (a.center().y - b.center().y) * down < 0.0;
        let before_across = |a: Rect, b: Rect| (a.center().x - b.center().x) * across < 0.0;
        assert!(
            before_down(chars, leader) && before_down(leader, cost),
            "{whose:?}: the Characters toward the center, then the Leader row, then the DON!! row"
        );
        for (name, r) in [("Stage", stage), ("Deck", deck)] {
            assert!(
                (r.center().y - leader.center().y).abs() <= 1.0,
                "{whose:?}: the {name} {r:?} is in the Leader's row {leader:?}"
            );
        }
        for (name, r) in [("DON!! deck", don_deck), ("Trash", trash)] {
            assert!(
                (r.center().y - cost.center().y).abs() <= 1.0,
                "{whose:?}: the {name} {r:?} is in the Cost area's row {cost:?}"
            );
        }
        for (name, r) in [("Cost area", cost), ("DON!! deck", don_deck), ("Trash", trash)] {
            assert!(
                r.max.y <= leader.min.y + 0.5 || r.min.y >= leader.max.y - 0.5,
                "{whose:?}: the {name} {r:?} is out of the Leader's row {leader:?}"
            );
        }
        assert!(
            before_across(leader, stage) && before_across(stage, deck),
            "{whose:?}: the Stage is past the Leader, the Deck past the Stage"
        );
        assert!(
            before_across(don_deck, cost) && before_across(cost, trash),
            "{whose:?}: the DON!! deck at the Cost area's Life end, the Trash at its far end"
        );
        for r in [chars, leader, stage, cost, deck, trash] {
            assert!(
                before_across(life, r),
                "{whose:?}: Life is at the near side"
            );
        }
        for r in [chars, leader, stage, deck] {
            assert!(
                before_down(life, cost) && life.min.y <= r.min.y + 0.5 && life.max.y >= r.max.y - 0.5,
                "{whose:?}: Life {life:?} runs beside the first two rows, past {r:?}"
            );
        }
    }
    let margin = rect_of::<LeftMargin>(&mut app);
    assert!(
        margin.max.x <= bots.min.x + 0.5 && margin.max.x <= mine.min.x + 0.5,
        "the left margin {margin:?} is left of the mats {bots:?} {mine:?}"
    );
}

/// The mat as the site lays it out, over walked games at 1280×800: Life is a column at the left
/// of my mat, running the Characters row and the Leader row but not the DON!! row, with the
/// Characters across the rest of the first row. The Leader is in the mat's middle, the Stage and
/// then the Deck past it. The DON!! deck is under Life, the Cost area across the middle and the
/// Trash at the right. The bot's mat is the same turned half a turn: Life on the right, every row
/// running the other way, the DON!! row on top.
#[test]
fn the_mat_is_laid_out_like_the_site() {
    use ZoneName::*;
    let mut checked = 0;
    walk(&GAMES, |app| {
        let at = format!("move {}", serial(app));
        for whose in [Whose::Mine, Whose::Bots] {
            let m = mat(app, whose);
            let z = |app: &mut App, name| zone_rect(app, whose, name);
            let [chars, life, leader, stage, deck, don_deck, cost, trash] = [
                Characters, Life, Leader, Stage, Deck, DonDeck, CostArea, Trash,
            ]
            .map(|name| z(app, name));
            // Mine runs left to right and down from the center; the bot's is turned half a turn.
            let sign = match whose {
                Whose::Mine => 1.0,
                Whose::Bots => -1.0,
            };
            let before = |a: Rect, b: Rect| {
                if sign > 0.0 {
                    a.max.x <= b.min.x + 0.5
                } else {
                    a.min.x >= b.max.x - 0.5
                }
            };
            let first = |a: Rect, b: Rect| (b.center().x - a.center().x) * sign > 0.0;
            let down = |a: Rect, b: Rect| (b.center().y - a.center().y) * sign > 0.0;
            assert!(
                before(life, chars) && before(life, leader),
                "{at}: {whose:?}'s Life {life:?} is at the near side of the Characters {chars:?} \
                 and the Leader {leader:?}"
            );
            assert!(
                down(chars, leader) && down(leader, cost),
                "{at}: {whose:?}: the Characters, then the Leader row, then the DON!! row"
            );
            let (top, bottom) = (
                chars.min.y.min(leader.min.y),
                chars.max.y.max(leader.max.y),
            );
            assert!(
                life.min.y <= top + 0.5 && life.max.y >= bottom - 0.5,
                "{at}: {whose:?}'s Life {life:?} spans the Characters row and the Leader row \
                 ({top} to {bottom})"
            );
            for r in [cost, don_deck, trash] {
                assert!(
                    !overlap(life, r),
                    "{at}: {whose:?}'s Life {life:?} reaches into the DON!! row {r:?}"
                );
            }
            assert!(
                don_deck.center().x >= life.min.x - 0.5 && don_deck.center().x <= life.max.x + 0.5,
                "{at}: {whose:?}'s DON!! deck {don_deck:?} is under Life {life:?}"
            );
            assert!(
                down(life, don_deck),
                "{at}: {whose:?}'s DON!! deck {don_deck:?} is past Life {life:?}"
            );
            for (name, r) in [("Stage", stage), ("Deck", deck)] {
                assert!(
                    (r.center().y - leader.center().y).abs() <= 1.0,
                    "{at}: {whose:?}'s {name} {r:?} is in the Leader's row {leader:?}"
                );
            }
            assert!(
                first(leader, stage) && first(stage, deck),
                "{at}: {whose:?}: the Leader, the Stage, then the Deck"
            );
            assert!(
                (trash.center().y - cost.center().y).abs() <= 1.0
                    && (don_deck.center().y - cost.center().y).abs() <= 1.0,
                "{at}: {whose:?}'s Cost area {cost:?}, DON!! deck {don_deck:?} and Trash \
                 {trash:?} share the bottom row"
            );
            assert!(
                first(don_deck, cost) && first(cost, trash),
                "{at}: {whose:?}: the DON!! deck, the Cost area, then the Trash"
            );
            assert!(
                (leader.center().x - m.center().x).abs() <= 0.02 * m.width(),
                "{at}: {whose:?}'s Leader {leader:?} is in the middle of {m:?}"
            );
        }
        checked += 1;
    });
    assert!(checked >= 100, "{checked} positions checked");
}

/// Each mat is tinted by its side, clearly: the bot's has well more red than blue, mine well more
/// blue than red, and both stay dark. Each has an edge of its own tint, brighter than the mat, and
/// a glow.
#[test]
fn the_mats_are_tinted_by_side() {
    let dir = TempDir::new("mat-tint");
    let mut app = layout_app(&dir.0);
    let setup = setup(&app, First::Me, 5);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 3);
    let mut q = app
        .world_mut()
        .query::<(&Mat, &BackgroundColor, &BorderColor, Has<bevy::ui::BoxShadow>)>();
    let mats: Vec<(Whose, Srgba, Srgba, bool)> = q
        .iter(app.world())
        .map(|(m, c, e, glow)| (m.0, c.0.to_srgba(), e.top.to_srgba(), glow))
        .collect();
    assert_eq!(mats.len(), 2, "two mats");
    for (whose, c, edge, glow) in mats {
        assert!(
            c.red < 0.3 && c.green < 0.3 && c.blue < 0.3,
            "{whose:?}'s mat {c:?} is dark"
        );
        let tint = |c: Srgba| match whose {
            Whose::Bots => c.red - c.blue,
            Whose::Mine => c.blue - c.red,
        };
        assert!(tint(c) >= 0.05, "{whose:?}'s mat {c:?} is tinted by side");
        assert!(
            tint(edge) > tint(c) && edge.red + edge.green + edge.blue > c.red + c.green + c.blue,
            "{whose:?}'s edge {edge:?} is a brighter tint than its mat {c:?}"
        );
        assert!(glow, "{whose:?}'s mat glows");
    }
}

/// One mat card box and the boxes of a zone, for the side-column checks: the zone's own box and
/// those of its cards.
fn zone_boxes(app: &mut App, whose: Whose, name: ZoneName) -> Vec<Rect> {
    let zone = zone_of(app, whose, name);
    let menus = entities::<With<MoveSpot>>(app);
    let mut boxes = vec![rect(app, zone)];
    for e in entities::<
        Or<(
            With<CardNode>,
            With<TuckedDon>,
            With<CostDon>,
            With<LifeCard>,
            With<DeckPile>,
            With<DonDeckPile>,
        )>,
    >(app)
    {
        if under(app, e, zone) && !menus.iter().any(|&m| under(app, e, m)) {
            boxes.push(turned(app, e));
        }
    }
    boxes
}

/// Rulings R42 and R50 as amended by the navy table, over walked games in windows from 1280×800 to
/// 5:4 and wide: each mat has a Life column at one side that spans the Characters row and the
/// Leader row, and stops short of the DON!! row. Nothing in the first two rows reaches into it,
/// and nothing in the DON!! row lies beside it but the DON!! deck, under it. Both Leaders sit in
/// the middle of the mats. Every window also passes `check_in`.
#[test]
fn the_life_column_spans_two_rows() {
    use ZoneName::*;
    let mut checked = 0;
    for shape in std::iter::once(SMALLEST).chain(OTHER_SHAPES) {
        walk_in(shape, &GAMES, |app| {
            let at = format!("{:?} move {}", shape.0, serial(app));
            let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
            let table_middle = mine.center().x;
            for (whose, m) in [(Whose::Mine, mine), (Whose::Bots, bots)] {
                let life = zone_rect(app, whose, Life);
                let life_boxes = zone_boxes(app, whose, Life);
                let mut first_rows = Vec::new();
                for name in [Characters, Leader, Stage, Deck] {
                    first_rows.extend(zone_boxes(app, whose, name));
                }
                for o in &life_boxes {
                    for b in &first_rows {
                        assert!(
                            o.max.x <= b.min.x + 0.5 || o.min.x >= b.max.x - 0.5,
                            "{at}: {whose:?}'s Life box {o:?} reaches over {b:?}"
                        );
                    }
                }
                let rows = [Characters, Leader].map(|name| zone_rect(app, whose, name));
                let (top, bottom) = (
                    rows.iter().map(|r| r.min.y).fold(f32::MAX, f32::min),
                    rows.iter().map(|r| r.max.y).fold(f32::MIN, f32::max),
                );
                assert!(
                    life.min.y <= top + 0.5 && life.max.y >= bottom - 0.5,
                    "{at}: {whose:?}'s Life column {life:?} spans both rows, {top} to {bottom}"
                );
                assert!(
                    life.height() <= 0.8 * m.height(),
                    "{at}: {whose:?}'s Life column is {} of the mat's {}: it reaches the DON!! row",
                    life.height(),
                    m.height()
                );
                for name in [CostArea, Trash, DonDeck] {
                    for b in zone_boxes(app, whose, name) {
                        for o in &life_boxes {
                            assert!(
                                !overlap(*o, b),
                                "{at}: {whose:?}'s Life box {o:?} reaches into the DON!! row, \
                                 {b:?}"
                            );
                        }
                    }
                }
                let leader = zone_of(app, whose, Leader);
                let card = under_of::<CardNode>(app, leader)[0];
                let x = turned(app, card).center().x;
                assert!(
                    (x - table_middle).abs() <= 2.0,
                    "{at}: {whose:?}'s Leader is at {x}, the mats' middle at {table_middle}"
                );
            }
            check_in(app, shape);
            checked += 1;
        });
    }
    assert!(checked >= 600, "{checked} positions checked");
}

/// Ruling R50, on both mats, with ten DON!! in a Cost area (five rested, or all ten) and a Stage
/// on each mat: the DON!! deck pile, under Life, and every cost-area DON!! lie in the mat's outer
/// row, past the Leader row and clear of it, of the Life column and of the Trash, the pile at the
/// Life end and the Trash at the other. Each DON!! shows at least 30 points of its own width at
/// 1280×800 and 20 in every other window checked. The Leader row holds the Leader in the middle,
/// the Stage past it, and the Deck past the Stage.
#[test]
fn don_have_a_row_of_their_own() {
    use ZoneName::*;
    let dir = TempDir::new("don-row");
    for shape in std::iter::once(SMALLEST).chain(OTHER_SHAPES) {
        let least = if shape.0 == SMALLEST.0 { 30.0 } else { 20.0 };
        for (mine, bots) in [((5, 5), (0, 10)), ((0, 10), (5, 5))] {
            let mut app = built_in(
                &dir.0,
                shape,
                |_| {},
                |s| {
                    s.don(Seat::P0, mine.0, mine.1, 0)
                        .don(Seat::P1, bots.0, bots.1, 0)
                        .field(Seat::P0, &[STAGE, FILLER])
                        .field(Seat::P1, &[STAGE, FILLER])
                        .life(Seat::P0, &[FILLER; 4])
                        .life(Seat::P1, &[FILLER; 4])
                        .rest_leader(Seat::P0)
                        .rest_leader(Seat::P1)
                },
            );
            for (whose, (active, rested)) in [(Whose::Mine, mine), (Whose::Bots, bots)] {
                let at = format!(
                    "{:?} {whose:?} with {active} active and {rested} rested",
                    shape.0
                );
                let m = mat(&mut app, whose);
                let leader_zone = zone_rect(&mut app, whose, Leader);
                let stage_zone = zone_rect(&mut app, whose, Stage);
                let leader_row = leader_zone.union(stage_zone);
                let outer = [Life, Trash].map(|name| zone_rect(&mut app, whose, name));
                let life = outer[0];
                let past_leader_row = |r: Rect| match whose {
                    Whose::Mine => r.min.y >= leader_row.max.y - 0.5,
                    Whose::Bots => r.max.y <= leader_row.min.y + 0.5,
                };
                let pile = zone_of(&mut app, whose, DonDeck);
                let pile = under_of::<DonDeckPile>(&mut app, pile)[0];
                let pile = rect(&app, pile);
                assert!(
                    past_leader_row(pile) && inside(m, pile),
                    "{at}: the DON!! deck {pile:?} is in the outer row of {m:?}, past {leader_row:?}"
                );
                for o in outer {
                    assert!(
                        !overlap(pile, o),
                        "{at}: the DON!! deck {pile:?} covers {o:?}"
                    );
                }
                let area = zone_of(&mut app, whose, CostArea);
                let dons = under_of::<CostDon>(&mut app, area);
                assert_eq!(dons.len(), 10, "{at}: ten DON!! cards");
                for (&e, strip) in dons.iter().zip(strips(&app, &dons, false)) {
                    let r = turned(&app, e);
                    assert!(
                        strip >= least - 0.5,
                        "{at}: a DON!! card at {r:?} shows {strip} points"
                    );
                    assert!(
                        past_leader_row(r) && inside(m, r),
                        "{at}: a DON!! card at {r:?} is in the outer row of {m:?}, past \
                         {leader_row:?}"
                    );
                    for (what, o) in [
                        ("the DON!! deck", pile),
                        ("the Life column", outer[0]),
                        ("the Trash", outer[1]),
                    ] {
                        assert!(
                            !overlap(r, o),
                            "{at}: a DON!! card at {r:?} covers {what} {o:?}"
                        );
                    }
                    assert!(
                        (pile.center().x - life.center().x).abs()
                            < (r.center().x - life.center().x).abs(),
                        "{at}: the DON!! deck {pile:?} is nearer Life than a DON!! card {r:?}"
                    );
                    assert!(
                        (pile.center().x - outer[1].center().x).abs()
                            > (pile.center().x - r.center().x).abs(),
                        "{at}: the Trash {:?} is past a DON!! card {r:?}",
                        outer[1]
                    );
                }
                assert!(
                    (pile.center().x - life.center().x).abs() <= 1.0,
                    "{at}: the DON!! deck {pile:?} is under the Life column {life:?}"
                );
                let words = format!("{active} active · {rested} rested");
                assert!(
                    texts_under(&mut app, area).contains(&words),
                    "{at}: the Cost area says {words:?}"
                );
                // The Leader row: the Leader in the middle, the Stage past it, nothing else.
                let leader = zone_of(&mut app, whose, Leader);
                let leader = under_of::<CardNode>(&mut app, leader)[0];
                let leader = turned(&app, leader);
                let stage = zone_of(&mut app, whose, Stage);
                let stage = under_of::<CardNode>(&mut app, stage)[0];
                let stage = turned(&app, stage);
                assert!(
                    (leader.center().x - m.center().x).abs() <= 2.0,
                    "{at}: the Leader {leader:?} is in the middle of {m:?}"
                );
                let past = match whose {
                    Whose::Mine => stage.min.x >= leader.max.x,
                    Whose::Bots => stage.max.x <= leader.min.x,
                };
                assert!(
                    past,
                    "{at}: the Stage {stage:?} is past the Leader {leader:?}"
                );
                let deck = zone_of(&mut app, whose, Deck);
                let deck = under_of::<DeckPile>(&mut app, deck)[0];
                let deck = rect(&app, deck);
                let deck_past = match whose {
                    Whose::Mine => deck.min.x >= stage.max.x,
                    Whose::Bots => deck.max.x <= stage.min.x,
                };
                assert!(
                    deck_past,
                    "{at}: the Deck {deck:?} is past the Stage {stage:?}"
                );
                let band = Rect::new(m.min.x, leader_zone.min.y, m.max.x, leader_zone.max.y);
                for name in [Characters, CostArea, DonDeck, Trash] {
                    for r in zone_boxes(&mut app, whose, name) {
                        assert!(
                            !overlap(r, band),
                            "{at}: {name:?}'s box {r:?} is in the Leader row {band:?}"
                        );
                    }
                }
            }
            check_in(&mut app, shape);
        }
    }
}

/// Ruling R45 as amended by the navy table: the Life cards lie sideways up the Life column, which
/// spans two rows of the mat. Five run at least 85% of the column's height; eight each show at
/// least a 12-point strip; one is one card. The top card, drawn over the others, shows whole at
/// the outer end: the bottom of the column on my mat, the top of the bot's. The count stays. Both
/// mats.
#[test]
fn life_fans_up_the_side() {
    let dir = TempDir::new("life-fan");
    for (mine, bots) in [(5, 8), (8, 1), (1, 5)] {
        let mut app = built(
            &dir.0,
            |_| {},
            |s| {
                s.life(Seat::P0, &vec![FILLER; mine])
                    .life(Seat::P1, &vec![FILLER; bots])
            },
        );
        for (whose, n) in [(Whose::Mine, mine), (Whose::Bots, bots)] {
            let at = format!("{whose:?} with {n} Life");
            let zone = zone_of(&mut app, whose, ZoneName::Life);
            let column = rect(&app, zone);
            let cards = under_of::<LifeCard>(&mut app, zone);
            assert_eq!(cards.len(), n, "{at}: one card per Life");
            let boxes: Vec<Rect> = cards.iter().map(|&c| turned(&app, c)).collect();
            for r in &boxes {
                assert!(
                    inside(column, *r),
                    "{at}: a Life card {r:?} leaves its column {column:?}"
                );
            }
            let top_edge = boxes.iter().map(|r| r.min.y).fold(f32::MAX, f32::min);
            let bottom_edge = boxes.iter().map(|r| r.max.y).fold(f32::MIN, f32::max);
            if n >= 5 {
                let span = bottom_edge - top_edge;
                assert!(
                    span >= 0.85 * column.height() - 0.5,
                    "{at}: the stack runs {span} of the column's {}",
                    column.height()
                );
            }
            let shown = strips(&app, &cards, true);
            for (r, strip) in boxes.iter().zip(&shown) {
                assert!(
                    *strip >= 12.0 - 0.5,
                    "{at}: the Life card at {r:?} shows a {strip}-point strip"
                );
            }
            let top = (0..n)
                .max_by_key(|&i| drawn_at(&app, cards[i]))
                .expect("a Life card");
            let t = boxes[top];
            assert!(
                shown[top] >= t.height() - 0.5,
                "{at}: the top card {t:?} shows whole, {}",
                shown[top]
            );
            let outer = match whose {
                Whose::Mine => {
                    (t.max.y - bottom_edge).abs() <= 0.5 && (column.max.y - t.max.y) <= 1.0
                }
                Whose::Bots => (t.min.y - top_edge).abs() <= 0.5 && (t.min.y - column.min.y) <= 1.0,
            };
            assert!(
                outer,
                "{at}: the top card {t:?} is at the outer end of {column:?}"
            );
            assert!(
                texts_under(&mut app, zone).contains(&n.to_string()),
                "{at}: the count"
            );
        }
    }
}

/// The Leader row runs the mat's full width, over the lower part of the Life column, so the
/// pointer must still reach what lies in that column: a click on a face-up Life card reads it.
/// Scenarios can't turn a Life card face up, so this checks the pointer's target at the Leader's
/// height in the middle of the Life column, where the top Life card lies: the Life zone itself,
/// not the Leader row's boxes. Both mats.
#[test]
fn the_pointer_reaches_the_life_column_beside_the_leader() {
    let dir = TempDir::new("life-pointer");
    let mut app = built(
        &dir.0,
        pickable,
        |s| {
            s.life(Seat::P0, &[FILLER; 5])
                .life(Seat::P1, &[FILLER; 5])
        },
    );
    for whose in [Whose::Mine, Whose::Bots] {
        let life = zone_of(&mut app, whose, ZoneName::Life);
        let at = Vec2::new(
            rect(&app, life).center().x,
            zone_rect(&mut app, whose, ZoneName::Leader).center().y,
        );
        assert!(
            rect(&app, life).contains(at),
            "{whose:?}: the point {at:?} is in the Life column"
        );
        assert!(
            reaches(&mut app, at, life),
            "{whose:?}: the pointer at {at:?} reaches the Life column, not the Leader row over it"
        );
    }
}

/// The middle of the part of each box that shows, left to right: the strip no box after it
/// covers.
fn strip_middles(app: &App, boxes: &[Entity]) -> Vec<Vec2> {
    boxes
        .iter()
        .zip(strips(app, boxes, false))
        .map(|(&e, strip)| {
            let r = turned(app, e);
            Vec2::new(r.min.x + strip / 2.0, r.center().y)
        })
        .collect()
}

/// Opens the tools menu and the Log, as clicks on their buttons do.
fn open_panels(app: &mut App) {
    send(app, UiCommand::ToggleTools);
    send(app, UiCommand::ToggleLog);
    updates(app, 3);
}

/// The tools menu, on the left.
fn tools_panel(app: &mut App) -> Rect {
    rect_of::<ToolsPanel>(app)
}

/// The side panel, on the right.
fn side_panel(app: &mut App) -> Rect {
    rect_of::<SidePanel>(app)
}

/// Rulings R55 and R57, over walked games at 1280×800, taller and wider: with both panels closed the
/// table is the whole window. It holds the left margin, the mats and the right margin side by side, the
/// bot's mat over the banner over mine, with the hands in the margins, and nothing is under my mat
/// but the window's edge. The banner and the gaps
/// between the mats take at most `BANNER` and `MATS_GAP` grown by the row scale.
#[test]
fn the_table_is_the_window_with_both_panels_closed() {
    let mut checked = 0;
    for shape in [SMALLEST, OTHER_SHAPES[0], OTHER_SHAPES[2]] {
        walk_in(shape, &GAMES, |app| {
            let at = format!("{:?} move {}", shape.0, serial(app));
            let (left, right) = (rect_of::<LeftMargin>(app), rect_of::<RightMargin>(app));
            let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
            let (table, banner) = (table_rect(app), rect_of::<Banner>(app));
            for (name, r) in [
                ("the left margin", left),
                ("the right margin", right),
                ("the bot's mat", bots),
                ("my mat", mine),
                ("the banner", banner),
            ] {
                assert!(inside(table, r), "{at}: {name} {r:?} lies in the table {table:?}");
            }
            let parts = [
                ("the bot's hand", rect_of::<BotHand>(app), right),
                ("my hand", rect_of::<MyHand>(app), left),
            ];
            for (name, r, margin) in parts {
                assert!(
                    inside(margin, r),
                    "{at}: {name} {r:?} lies in its margin {margin:?}"
                );
            }
            let window = shape.rect();
            assert!(
                (table.min - window.min).abs().max_element() <= 1.0
                    && (table.max - window.max).abs().max_element() <= 1.0,
                "{at}: the table {table:?} is the window {window:?}"
            );
            assert!(
                entities::<Or<(With<ToolsPanel>, With<SidePanel>)>>(app).is_empty(),
                "{at}: no panel is open"
            );
            assert!(
                bots.max.y <= banner.min.y + 0.5 && banner.max.y <= mine.min.y + 0.5,
                "{at}: the bot's mat {bots:?}, the banner {banner:?}, my mat {mine:?}, top to bottom"
            );
            let edge = shape.rect().max.y;
            assert!(
                edge - mine.max.y <= 4.0,
                "{at}: under my mat {mine:?} is only the window's edge {edge}"
            );
            let apart = mine.min.y - bots.max.y;
            let most = (BANNER + 2.0 * 4.0) * shape.scale() + 1.5;
            assert!(apart <= most, "{at}: the mats are {apart} apart, at most {most}");
            checked += 1;
        });
    }
    assert!(checked >= 450, "{checked} positions checked");
}

/// The bot's hand count's words: "1 card" or "N cards", and ", K known" when I know some.
fn count_words(n: usize, known: usize) -> String {
    let cards = if n == 1 {
        "1 card".to_owned()
    } else {
        format!("{n} cards")
    };
    if known > 0 {
        format!("{cards}, {known} known")
    } else {
        cards
    }
}

/// The bot's hand at one position (rulings R48 and R55): one back or one face per card it holds,
/// each at least hand size, all inside the right margin; the cards I know face up, tagged "Known"; the
/// count in words at `style::TITLE` or larger. Returns the known cards seen.
fn check_bot_hand(app: &mut App) -> usize {
    let at = format!("move {}", serial(app));
    let board = play(app).session.board(play(app).show_all);
    let n = usize::from(board.opp.hand_count);
    let known = if play(app).show_all {
        0
    } else {
        board.opp.hand.len()
    };
    let hand = one::<BotHand>(app);
    let column = rect_of::<RightMargin>(app);
    let backs: Vec<Entity> = entities::<With<CardBack>>(app)
        .into_iter()
        .filter(|&e| under(app, e, hand))
        .collect();
    let faces: Vec<RowCard> = cards_under(app, hand);
    assert_eq!(
        backs.len() + faces.len(),
        n,
        "{at}: one box per card of the bot's {n}"
    );
    let want_faces = if play(app).show_all { n } else { known };
    assert_eq!(faces.len(), want_faces, "{at}: the faces shown");
    for r in backs
        .iter()
        .map(|&e| rect(app, e))
        .chain(faces.iter().map(|c| c.3))
    {
        assert!(
            r.width() >= HAND.x - 0.5 && r.height() >= HAND.y - 0.5,
            "{at}: a card of the bot's hand is {r:?}"
        );
        assert!(
            inside(column, r),
            "{at}: a card of the bot's hand {r:?} leaves the right margin {column:?}"
        );
    }
    let known_boxes = entities::<With<KnownCard>>(app);
    assert_eq!(known_boxes.len(), known, "{at}: the known cards");
    for &k in &known_boxes {
        assert!(
            texts_under(app, k).contains(&"Known".to_owned()),
            "{at}: a known card carries the tag: {:?}",
            texts_under(app, k)
        );
    }
    let mut q = app.world_mut().query::<(Entity, &Text, &TextFont)>();
    let texts: Vec<(Entity, String, f32)> = q
        .iter(app.world())
        .map(|(e, t, f)| {
            let size = match f.font_size {
                bevy::text::FontSize::Px(p) => p,
                _ => 0.0,
            };
            (e, t.0.replace('\u{a0}', " "), size)
        })
        .collect();
    let want = count_words(n, known);
    let said = texts
        .iter()
        .find(|(e, t, _)| *t == want && under(app, *e, hand));
    assert!(
        said.is_some_and(|&(_, _, size)| size >= optcg_app::style::TITLE),
        "{at}: the bot's hand says {want:?} in big words: {:?}",
        texts_under(app, hand)
    );
    known
}

/// Rulings R48 and R55: with 0, 1, 5 and 10 cards in the bot's hand, one back per card, at least
/// hand size, inside the right margin, and the count in big words. With show-everything on, its faces
/// instead, each opening large when clicked; a back opens nothing. Over walked
/// games, the cards I know are face up and tagged.
#[test]
fn the_bot_hand_is_easy_to_count() {
    let dir = TempDir::new("bot-hand");
    const POOL: [&str; 10] = [
        "OP17-045", "OP17-052", "OP17-050", "OP08-051", "OP17-054", "OP17-046", "OP17-044",
        "OP17-049", "OP17-040", "OP17-048",
    ];
    for n in [0, 1, 5, 10] {
        let mut app = built(&dir.0, pickable, |s| s.hand(Seat::P1, &POOL[..n]));
        assert_eq!(
            usize::from(play(&app).session.board(false).opp.hand_count),
            n
        );
        check_bot_hand(&mut app);
        if n == 0 {
            continue;
        }
        let hand = one::<BotHand>(&mut app);
        let backs: Vec<Entity> = entities::<With<CardBack>>(&mut app)
            .into_iter()
            .filter(|&e| under(&app, e, hand))
            .collect();
        let middles = strip_middles(&app, &backs);
        assert!(
            reaches(&mut app, middles[0], backs[0]),
            "the mouse is over a back"
        );
        click_at(&mut app, middles[0]);
        assert_eq!(play(&app).reading, None, "a click on a back reads nothing");
        assert!(entities::<With<optcg_app::CardReader>>(&mut app).is_empty());

        send(&mut app, UiCommand::ToggleShowAll);
        updates(&mut app, 2);
        check_bot_hand(&mut app);
        for i in 0..n {
            // Reading redraws the board, so the faces are found again each time.
            let hand = one::<BotHand>(&mut app);
            let faces = cards_under(&mut app, hand);
            let boxes: Vec<Entity> = faces.iter().map(|c| c.0).collect();
            let at = strip_middles(&app, &boxes)[i];
            assert!(
                reaches(&mut app, at, boxes[i]),
                "the mouse at {at} is over face {i}"
            );
            click_at(&mut app, at);
            assert_eq!(
                play(&app).reading.map(|p| p.card),
                Some(faces[i].2),
                "a click on face {i} reads it"
            );
            send(&mut app, UiCommand::CloseReader);
            updates(&mut app, 2);
        }
    }
    let mut known = 0;
    walk(&MORE_GAMES, |app| known += check_bot_hand(app));
    assert!(known > 0, "a card of the bot's hand was known");
}

/// Rulings R49 and R55: with 1, 5, 7 and 10 cards in my hand at 1280×800, each shows at least 24
/// points of its own width, all inside the left margin, in one row or two. A click on what shows of
/// each opens its menu if it has moves, else reads it.
#[test]
fn my_hand_fits_the_left_margin() {
    let dir = TempDir::new("my-hand");
    const POOL: [&str; 10] = [
        "OP17-045", "OP17-052", "OP17-050", "OP08-051", "OP17-054", "OP17-046", "OP17-044",
        "OP17-049", "OP17-040", "OP17-048",
    ];
    let mut met = Met::default();
    for n in [1, 5, 7, 10] {
        let mut app = built(&dir.0, pickable, |s| s.hand(Seat::P0, &POOL[..n]));
        let at = format!("{n} cards");
        check_margins(&mut app, SMALLEST, &mut met);
        let column = rect_of::<LeftMargin>(&mut app);
        let rows = hand_rows(&mut app);
        assert_eq!(rows.iter().map(Vec::len).sum::<usize>(), n, "{at}");
        for row in 0..rows.len() {
            for i in 0..rows[row].len() {
                // A click redraws the board, so the boxes are found again each time.
                let rows = hand_rows(&mut app);
                let boxes: Vec<Entity> = rows[row].iter().map(|c| c.0).collect();
                let strip = strips(&app, &boxes, false)[i];
                assert!(
                    strip >= 24.0 - 0.5,
                    "{at}: card {i} of row {row} shows {strip}"
                );
                let (card, uid, idx, r) = rows[row][i];
                assert!(
                    inside(column, r),
                    "{at}: {r:?} leaves the left margin {column:?}"
                );
                let middle = strip_middles(&app, &boxes)[i];
                assert!(
                    reaches(&mut app, middle, card),
                    "{at}: the mouse at {middle} is over card {i} of row {row}"
                );
                let moves = play(&app)
                    .session
                    .board(false)
                    .me
                    .hand
                    .iter()
                    .any(|b| b.uid == uid && b.actionable);
                click_at(&mut app, middle);
                if moves {
                    assert_eq!(
                        play(&app).selected,
                        uid,
                        "{at}: a click there opens its menu"
                    );
                } else {
                    assert_eq!(
                        play(&app).reading,
                        Some(optcg_app::Pointed { card: idx, uid }),
                        "{at}: a click there reads it"
                    );
                }
                send(&mut app, UiCommand::Deselect);
                send(&mut app, UiCommand::CloseReader);
                updates(&mut app, 2);
            }
        }
    }
    assert!(met.two_rows > 0, "my hand took two rows");
    assert!(met.fanned > 0, "my hand's cards overlapped");
}

/// A board at 1280×800 where I just played Mr. 3 from a hand of `hand` more cards, and decide what
/// to do with the four cards he shows me.
fn searching(dir: &std::path::Path, hand: usize, more: impl FnOnce(&mut App)) -> App {
    searching_top(dir, hand, CROSS_GUILD_TOP, more)
}

/// `searching`, the four cards on top of my deck being `top`.
fn searching_top(
    dir: &std::path::Path,
    hand: usize,
    top: [&str; 4],
    more: impl FnOnce(&mut App),
) -> App {
    searching_in(dir, SMALLEST, hand, top, more)
}

/// `searching_top` in a window of `shape`.
fn searching_in(
    dir: &std::path::Path,
    shape: Shape,
    hand: usize,
    top: [&str; 4],
    more: impl FnOnce(&mut App),
) -> App {
    let mut app = layout_app_sized(dir, shape.0);
    more(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    mr3_search(&mut app, hand, top);
    app
}

/// Whether `entity`'s list shows all it holds: nothing to scroll.
fn fits(app: &App, list: Entity) -> bool {
    let node = app.world().get::<ComputedNode>(list).expect("laid out");
    node.content_size().y <= node.size().y + 0.5
}

/// Escape pressed and let go, as the window sends them.
fn press_escape(app: &mut App) {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput};
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
    app.update();
}

/// The open trash looks, in the pop-up window: whose trash each shows.
fn looks(app: &mut App) -> Vec<(Entity, Whose)> {
    let mut q = app.world_mut().query::<(Entity, &PopUpWindow)>();
    q.iter(app.world())
        .filter_map(|(e, w)| match w.0 {
            optcg_app::Window::Trash(whose) => Some((e, whose)),
            optcg_app::Window::Moment(_) => None,
        })
        .collect()
}

fn trash_pile(app: &mut App, whose: Whose) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &TrashPile)>();
    q.iter(app.world())
        .find(|(_, t)| t.0 == whose)
        .map(|(e, _)| e)
        .expect("a Trash pile")
}

/// The card boxes of the trash look in reading order: row by row, left to right.
fn look_cards(app: &mut App, window: Entity) -> Vec<(Entity, CardIdx, Rect)> {
    cards_under(app, window)
        .into_iter()
        .filter(|c| app.world().get::<BannerCard>(c.0).is_none())
        .map(|(e, _, card, r)| (e, card, r))
        .collect()
}

/// The button labelled `label` inside `root`.
fn button_in(app: &mut App, root: Entity, label: &str) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Text, &ChildOf)>();
    let found: Vec<(Entity, Entity)> = q
        .iter(app.world())
        .filter(|(_, t, _)| t.0 == label)
        .map(|(e, _, p)| (e, p.parent()))
        .collect();
    found
        .into_iter()
        .find(|&(e, _)| under(app, e, root))
        .map(|(_, button)| button)
        .unwrap_or_else(|| panic!("a {label} button"))
}

/// Rulings R46 and R61: a click on a Trash pile opens the pop-up window, look only, on that trash:
/// every card of it, oldest first, at the window's card size, under its title and a Close button.
/// At 1280×800 the cards that don't fit scroll up and down under the wheel, beside a scrollbar, to
/// the last card whole, and a redraw keeps the place. Escape closes it once no menu is open, a
/// click on a Trash pile opens that trash and never closes it, so a click on the other pile, or the
/// header's button for it, switches to it, starting at the top, and a click on the pile shown leaves
/// it open; Close and the game's end close it. The window leaves the top of the bot's pile showing,
/// where the mouse reaches it, and the mouse reaches its Close button. Its scroll is kept by game
/// and side, so a move of the bot's while it is open leaves it where it was.
#[test]
fn the_trash_look_shows_every_card() {
    let dir = TempDir::new("trash-look");
    const POOL: [&str; 6] = [
        "OP17-045", "OP17-052", "OP17-050", "OP08-051", "OP09-056", "ST25-001",
    ];
    let mine: Vec<&str> = (0..50).map(|i| POOL[i % POOL.len()]).collect();
    let bots: Vec<&str> = (0..12).map(|i| POOL[(i + 3) % POOL.len()]).collect();
    let mut app = built(
        &dir.0,
        |app| {
            pickable(app);
            app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin)
                .add_systems(Update, optcg_app::keys);
        },
        |s| {
            s.trash(Seat::P0, &mine)
                .trash(Seat::P1, &bots)
                .life(Seat::P0, &[FILLER; 4])
                .life(Seat::P1, &[FILLER; 4])
                .hand(Seat::P0, &[FILLER; 3])
                .hand(Seat::P1, &[FILLER; 3])
        },
    );
    let board = play(&app).session.board(false);
    assert_eq!(board.me.trash.len(), 50);
    assert!(looks(&mut app).is_empty(), "no look until a click");
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    app.update();
    let open = looks(&mut app);
    assert_eq!(open.len(), 1, "a click on my Trash opens one window");
    assert_eq!(entities::<With<PopUpWindow>>(&mut app).len(), 1);
    let (window, whose) = open[0];
    assert_eq!(whose, Whose::Mine);
    assert!(
        texts_under(&mut app, window).contains(&"Your trash (50), oldest first".to_owned()),
        "the title: {:?}",
        texts_under(&mut app, window)
    );
    assert!(inside(WINDOW, rect(&app, window)), "the window is inside the window");
    let cards = look_cards(&mut app, window);
    assert_eq!(
        cards.iter().map(|c| c.1).collect::<Vec<_>>(),
        board.me.trash.iter().map(|b| b.card).collect::<Vec<_>>(),
        "one box per trash card, oldest first"
    );
    for &(_, _, r) in &cards {
        assert!(
            near(r.size(), Vec2::new(POPUP_CARD.0, POPUP_CARD.1)),
            "a card is {r:?}, want the window's card size"
        );
    }
    let shown = cards.iter().filter(|&&(e, _, _)| whole(&app, e)).count();
    let top = cards[0].2.center().y;
    let per_row = cards
        .iter()
        .filter(|c| (c.2.center().y - top).abs() < 1.0)
        .count();
    assert_eq!(
        (per_row, shown),
        (9, 27),
        "cards to a row, and cards that show whole with no scrolling, at 1280×800"
    );
    let (last, _, _) = *cards.last().expect("cards");
    assert!(!whole(&app, last), "the last card is past the end until scrolled");

    // Its Close button is in reach of the mouse, and the banner shows under the window.
    let close = button_in(&mut app, window, "Close");
    let at = rect(&app, close).center();
    assert!(reaches(&mut app, at, close), "the mouse reaches Close");

    let list = one::<PopUpCards>(&mut app);
    let mut q = app.world_mut().query::<&bevy::ui_widgets::Scrollbar>();
    assert!(
        q.iter(app.world()).any(|b| b.target == list),
        "a scrollbar beside the cards"
    );
    let first = look_cards(&mut app, window)[0].0;
    wheel(&mut app, first, Vec2::new(0.0, -10_000.0));
    updates(&mut app, 2);
    let window = looks(&mut app)[0].0;
    let cards = look_cards(&mut app, window);
    let (last, _, last_rect) = *cards.last().expect("cards");
    let list = rect_of::<PopUpCards>(&mut app);
    assert!(
        whole(&app, last) && inside(list, last_rect),
        "scrolled to the end, the last card {last_rect:?} shows whole in {list:?}: {:?}",
        visible(&app, last)
    );

    let leader = board.me.leader.uid.expect("my Leader");
    send(&mut app, UiCommand::Select(leader));
    updates(&mut app, 2);
    assert_eq!(
        entities::<With<MoveSpot>>(&mut app).len(),
        1,
        "the Leader's spot fills"
    );
    let window = looks(&mut app)[0].0;
    let (last, _, _) = *look_cards(&mut app, window).last().expect("cards");
    assert!(
        whole(&app, last),
        "the redraw keeps the look scrolled to its end: {:?}",
        visible(&app, last)
    );
    press_escape(&mut app);
    assert!(
        entities::<With<MoveSpot>>(&mut app).is_empty(),
        "Escape empties the spot first"
    );
    assert_eq!(looks(&mut app).len(), 1, "and leaves the look open");
    press_escape(&mut app);
    assert!(
        looks(&mut app).is_empty(),
        "then Escape closes the look"
    );

    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    // The window leaves the top of the bot's Trash pile showing, so a real click there reaches it
    // and opens that trash: it switches the look.
    let other = trash_pile(&mut app, Whose::Bots);
    let at = point_on(&mut app, other);
    click_at(&mut app, at);
    app.update();
    let open = looks(&mut app);
    assert_eq!(
        open.iter().map(|v| v.1).collect::<Vec<_>>(),
        vec![Whose::Bots],
        "a click on the bot's pile switches it"
    );
    let window = open[0].0;
    assert!(
        texts_under(&mut app, window).contains(&"The bot's trash (12), oldest first".to_owned())
    );
    let cards = look_cards(&mut app, window);
    assert_eq!(cards.len(), 12);
    assert!(
        whole(&app, cards[0].0),
        "the bot's trash has its own scroll: it starts at the top"
    );
    let other = trash_pile(&mut app, Whose::Bots);
    let at = point_on(&mut app, other);
    click_at(&mut app, at);
    app.update();
    assert_eq!(
        looks(&mut app).iter().map(|v| v.1).collect::<Vec<_>>(),
        vec![Whose::Bots],
        "a click on the pile of the trash shown leaves the look open"
    );
    // The header's button for the other trash switches back.
    let window = looks(&mut app)[0].0;
    let button = button_in(&mut app, window, "Your trash (50)");
    let at = rect(&app, button).center();
    assert!(reaches(&mut app, at, button), "the mouse reaches the switch button");
    click_at(&mut app, at);
    app.update();
    assert_eq!(
        looks(&mut app).iter().map(|v| v.1).collect::<Vec<_>>(),
        vec![Whose::Mine],
        "the header's button switches it"
    );
    let window = looks(&mut app)[0].0;
    let close = button_in(&mut app, window, "Close");
    activate(&mut app, close);
    app.update();

    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    let window = looks(&mut app)[0].0;
    let close = button_in(&mut app, window, "Close");
    activate(&mut app, close);
    app.update();
    assert!(looks(&mut app).is_empty(), "Close closes it");

    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    assert_eq!(looks(&mut app).len(), 1);
    send(&mut app, UiCommand::Concede);
    updates(&mut app, 2);
    assert!(looks(&mut app).is_empty(), "the game's end closes it");
}

/// The trash look is kept by game and side, not by decision: with my trash scrolled to its end, my
/// End turn and the bot's moves leave it scrolled where it was.
#[test]
fn the_trash_look_keeps_its_place_while_the_bot_moves() {
    let dir = TempDir::new("trash-look-bot-moves");
    const POOL: [&str; 3] = ["OP17-045", "OP17-052", "OP17-050"];
    let mine: Vec<&str> = (0..50).map(|i| POOL[i % POOL.len()]).collect();
    let mut app = built(
        &dir.0,
        |app| {
            pickable(app);
            app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
        },
        |s| s.trash(Seat::P0, &mine).hand(Seat::P1, &[FILLER; 3]),
    );
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    let window = looks(&mut app)[0].0;
    let first = look_cards(&mut app, window)[0].0;
    wheel(&mut app, first, Vec2::new(0.0, -10_000.0));
    updates(&mut app, 2);
    let window = looks(&mut app)[0].0;
    let (last, _, _) = *look_cards(&mut app, window).last().expect("cards");
    assert!(whole(&app, last), "scrolled to the end");

    // End my turn, and let the bot play a few moves, with the look open.
    let end = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| o.action == optcg_core::Action::EndTurn)
        .expect("End turn is offered");
    let before = serial(&app);
    let now = before;
    send(&mut app, UiCommand::Choose { serial: now, index: end.index });
    updates(&mut app, 2);
    for _ in 0..3 {
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            updates(&mut app, 2);
        }
    }
    assert!(serial(&app) > before + 1, "the game moved on while the look was open");
    assert_eq!(looks(&mut app).len(), 1, "the look is still open");
    let window = looks(&mut app)[0].0;
    let (last, _, _) = *look_cards(&mut app, window).last().expect("cards");
    assert!(
        whole(&app, last),
        "after the bot's moves the look is still scrolled to its end: {:?}",
        visible(&app, last)
    );
}

/// The banner's height and a margin's least width, in points at 1280×800 (ruling R55).
const BANNER: f32 = 64.0;
const MARGIN_MIN: f32 = 180.0;

/// The table: the node that holds both margins and the mats.
fn table_rect(app: &mut App) -> Rect {
    let left = one::<LeftMargin>(app);
    rect(
        app,
        app.world().get::<ChildOf>(left).expect("placed").parent(),
    )
}

/// Ruling R55, in every window the tests walk: a margin on each side of the mats, the same width
/// to a point and at least `MARGIN_MIN` grown by the row scale. My hand is in the left margin
/// with its bottom level with my mat's, the bot's hand in the right margin with its top level
/// with the bot's mat's, and End turn, when it is offered, in the right margin at the table's
/// bottom.
#[test]
fn the_table_has_margins_beside_the_mats() {
    let (mut checked, mut end_turns) = (0, 0);
    for shape in std::iter::once(SMALLEST).chain(OTHER_SHAPES) {
        let scale = shape.scale();
        walk_in(shape, &GAMES, |app| {
            let at = format!("{:?} move {}", shape.0, serial(app));
            let (left, right) = (rect_of::<LeftMargin>(app), rect_of::<RightMargin>(app));
            let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
            let table = table_rect(app);
            assert!(!overlap(left, right), "{at}: the margins overlap");
            for (name, m) in [("the bot's mat", bots), ("my mat", mine)] {
                assert!(
                    left.max.x <= m.min.x + 0.5 && m.max.x <= right.min.x + 0.5,
                    "{at}: {name} {m:?} lies between the margins {left:?} {right:?}"
                );
                assert!(!overlap(left, m) && !overlap(right, m), "{at}: {name}");
            }
            assert!(
                (left.width() - right.width()).abs() <= 1.0,
                "{at}: the margins are {} and {} wide",
                left.width(),
                right.width()
            );
            let least = MARGIN_MIN * scale - 0.5;
            assert!(
                left.width() >= least && right.width() >= least,
                "{at}: the margins are {} and {} wide, want {least}",
                left.width(),
                right.width()
            );
            let mats = bots.union(mine);
            assert!(
                (mats.center().x - table.center().x).abs() <= 1.0,
                "{at}: the mats {mats:?} are centered in the table {table:?}"
            );
            let hand = rect_of::<MyHand>(app);
            assert!(inside(left, hand), "{at}: my hand {hand:?} is in {left:?}");
            assert!(
                (hand.max.y - mine.max.y).abs() <= 8.0,
                "{at}: my hand {hand:?} is level with the bottom of my mat {mine:?}"
            );
            let bot_hand = rect_of::<BotHand>(app);
            assert!(
                inside(right, bot_hand),
                "{at}: the bot's hand {bot_hand:?} is in {right:?}"
            );
            assert!(
                (bot_hand.min.y - bots.min.y).abs() <= 8.0,
                "{at}: the bot's hand {bot_hand:?} is level with the top of its mat {bots:?}"
            );
            let ends = entities::<With<EndTurnButton>>(app);
            assert_eq!(ends.len(), usize::from(board_end_turn(app).is_some()), "{at}");
            if let Some(&end) = ends.first() {
                let r = rect(app, end);
                assert!(inside(right, r), "{at}: End turn {r:?} is in {right:?}");
                assert!(
                    (table.max.y - r.max.y).abs() <= 8.0,
                    "{at}: End turn {r:?} is at the bottom of the table {table:?}"
                );
                end_turns += 1;
            }
            checked += 1;
        });
    }
    assert!(checked >= 800, "{checked} positions checked");
    assert!(end_turns > 100, "End turn showed {end_turns} times");
}

/// The scroll area that holds the banner's words, under `PromptLines`.
fn words_area(app: &App, words: Entity) -> Entity {
    children_of(app, words)
        .into_iter()
        .find(|&c| app.world().get::<bevy::ui_widgets::ScrollArea>(c).is_some())
        .expect("the words' scroll area")
}

/// Ruling R55, as Review Focus 2 asks: the banner lies between the bot's mat and mine, at most
/// `BANNER` tall grown by the row scale, and nothing in it lies outside it, whatever the step
/// says: its words wrap to two lines and scroll beyond that. Its buttons show whole.
#[test]
fn the_banner_sits_between_the_mats() {
    let (mut checked, mut steps, mut buttons, mut narrow) = (0, 0, 0, 0);
    let (mut scrolled, mut reached) = (0, 0);
    // The last walk has the tools menu and the Log open, where the banner is narrowest.
    for (shape, games, panels) in [
        (SMALLEST, &MORE_GAMES[..], false),
        (OTHER_SHAPES[0], &GAMES[..], false),
        (OTHER_SHAPES[2], &GAMES[..], false),
        (SMALLEST, &MORE_GAMES[..], true),
    ] {
        let scale = shape.scale();
        walk_in(shape, games, |app| {
            if panels && !play(app).tools_open {
                open_panels(app);
            }
            let at = format!("{:?} panels {panels} move {}", shape.0, serial(app));
            let banner_entity = one::<Banner>(app);
            let banner = rect(app, banner_entity);
            if panels {
                assert!(banner.width() < 430.0, "{at}: the banner is {} wide", banner.width());
                narrow += 1;
            }
            let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
            assert!(
                bots.max.y <= banner.min.y + 0.5 && banner.max.y <= mine.min.y + 0.5,
                "{at}: the banner {banner:?} is between the mats {bots:?} and {mine:?}"
            );
            assert!(
                banner.height() <= BANNER * scale + 0.5,
                "{at}: the banner is {} tall",
                banner.height()
            );
            let node = app.world().get::<Node>(banner_entity).expect("a node");
            assert!(
                node.overflow.x != OverflowAxis::Visible
                    && node.overflow.y != OverflowAxis::Visible,
                "{at}: the banner cuts what reaches past it"
            );
            let words = one::<PromptLines>(app);
            let area = words_area(app, words);
            // The words and buttons scroll together when they are taller than the strip, as in
            // the narrowest banner, where the buttons wrap onto more rows than fit.
            let scroll = one::<optcg_app::BannerScroll>(app);
            let overflows = {
                let n = app.world().get::<ComputedNode>(scroll).expect("laid out");
                n.content_size().y > n.size().y + 1.0
            };
            scrolled += usize::from(overflows);
            let mut q = app.world_mut().query::<(Entity, &ComputedNode)>();
            let all: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
            for e in all {
                if e == banner_entity || !under(app, e, banner_entity) {
                    continue;
                }
                let is_button = app.world().get::<bevy::ui_widgets::Button>(e).is_some();
                let r = rect(app, e);
                let (across, down) = (
                    r.min.x >= banner.min.x - 0.5 && r.max.x <= banner.max.x + 0.5,
                    r.min.y >= banner.min.y - 0.5 && r.max.y <= banner.max.y + 0.5,
                );
                // Never too wide, scrolled or not. Too tall only inside the scroll area, and
                // only when it scrolls.
                let placed = app
                    .world()
                    .get::<ComputedNode>(e)
                    .is_some_and(|n| n.size() != Vec2::ZERO);
                assert!(
                    across || !placed,
                    "{at}: a node of the banner lies at {r:?}, wider than {banner:?}"
                );
                let held = overflows && (e == scroll || under(app, e, scroll));
                if !down && held {
                    if is_button {
                        // Scroll it into view: it shows whole and inside the banner.
                        let offset = r.min.y - rect(app, scroll).min.y;
                        app.world_mut()
                            .get_mut::<ScrollPosition>(scroll)
                            .expect("a scroll position")
                            .y = offset;
                        app.update();
                        let r = rect(app, e);
                        assert!(
                            whole(app, e) && inside(banner, r),
                            "{at}: a button of the banner scrolled to shows {:?} of {r:?}",
                            visible(app, e)
                        );
                        app.world_mut()
                            .get_mut::<ScrollPosition>(scroll)
                            .expect("a scroll position")
                            .y = 0.0;
                        app.update();
                        buttons += 1;
                        reached += 1;
                    }
                    continue;
                }
                // The words may be longer than their area, which cuts them, and a card's face
                // may be longer than the small card, which cuts it: every other node lies
                // inside the banner, uncut.
                let laid_out = app
                    .world()
                    .get::<ComputedNode>(e)
                    .is_some_and(|n| n.size() != Vec2::ZERO);
                let in_a_card = entities::<With<BannerCard>>(app)
                    .into_iter()
                    .any(|c| c != e && under(app, e, c));
                if laid_out && e != area && !under(app, e, area) && !in_a_card {
                    assert!(
                        inside(banner, r),
                        "{at}: a node of the banner lies at {r:?}, outside {banner:?}: {:?} in {:?}",
                        texts_under(app, e),
                        texts_under(app, banner_entity)
                    );
                }
                let v = visible(app, e);
                assert!(
                    inside(banner, v),
                    "{at}: a node of the banner shows at {v:?}, outside {banner:?}: {:?}",
                    texts_under(app, e)
                );
                if is_button {
                    assert!(
                        whole(app, e) && inside(banner, r),
                        "{at}: a button of the banner shows {v:?} of {r:?}"
                    );
                    buttons += 1;
                }
            }
            let words = rect_of::<PromptLines>(app);
            assert!(inside(banner, words), "{at}: the words {words:?}");
            assert!(inside(banner, rect(app, area)), "{at}: the words' area");
            checked += 1;
            steps += usize::from(play(app).session.board(false).step.is_some());
        });
    }
    assert!(checked >= 800, "{checked} positions checked");
    assert!(steps > 0, "an effect step showed in the banner");
    assert!(buttons > 0, "the banner held buttons");
    assert!(narrow > 100, "{narrow} positions with both panels open");
    assert!(
        scrolled > 0 && reached > 0,
        "the banner scrolled at {scrolled} positions and {reached} buttons were scrolled to"
    );

    // At a window moment (Mr. 3's search), with the panels closed and open, the banner keeps its
    // words between the mats, under the window.
    let dir = TempDir::new("banner-search");
    let mut app = searching(&dir.0, 5, |_| {});
    for panels in [false, true] {
        if panels {
            open_panels(&mut app);
        }
        let banner_entity = one::<Banner>(&mut app);
        let banner = rect(&app, banner_entity);
        let (bots, mine) = (mat(&mut app, Whose::Bots), mat(&mut app, Whose::Mine));
        assert!(
            bots.max.y <= banner.min.y + 0.5 && banner.max.y <= mine.min.y + 0.5,
            "search, panels {panels}: the banner {banner:?} is between the mats"
        );
        let step = one::<StepText>(&mut app);
        let shown = visible(&app, step);
        assert!(
            inside(banner, shown) && shown.height() > 10.0,
            "search, panels {panels}: the words show in the banner: {shown:?}"
        );
        one::<PopUpWindow>(&mut app);
    }
}

/// Rulings R55 and R57: Show everything's lists of hidden cards are at the top of the side panel on
/// the right, outside the table and over the Log, which starts closed and is opened first here.
#[test]
fn hidden_lists_sit_beside_the_log() {
    let dir = TempDir::new("hidden-lists");
    let mut app = built(&dir.0, |_| {}, |s| s.hand(Seat::P0, &[FILLER; 2]));
    assert!(entities::<With<HiddenLists>>(&mut app).is_empty(), "no lists with Show everything off");
    send(&mut app, UiCommand::ToggleLog);
    updates(&mut app, 3);
    assert!(entities::<With<HiddenLists>>(&mut app).is_empty(), "and none with the Log open");
    send(&mut app, UiCommand::ToggleShowAll);
    updates(&mut app, 3);
    let table = table_rect(&mut app);
    let (hidden, log) = (rect_of::<HiddenLists>(&mut app), rect_of::<LogSection>(&mut app));
    assert!(hidden.height() > 20.0, "the lists show: {hidden:?}");
    assert!(
        hidden.min.x >= table.max.x - 0.5 && !overlap(hidden, table),
        "the lists {hidden:?} are outside the table {table:?}"
    );
    assert!(
        hidden.max.y <= log.min.y + 0.5,
        "the lists {hidden:?} are over the log {log:?}"
    );
    let lists = one::<HiddenLists>(&mut app);
    let said = texts_under(&mut app, lists);
    assert!(said.contains(&"Hidden cards".to_owned()), "{said:?}");
    // The prompt no longer holds them.
    let banner = one::<Banner>(&mut app);
    assert!(
        !texts_under(&mut app, banner)
            .iter()
            .any(|t| t.starts_with("Hidden cards")),
        "the banner holds no lists"
    );
}

/// The least of its width a card of my hand shows in one row, at 1280×800 (ruling R49).
const LEAST_SHOWN: f32 = 24.0;

/// One position with the tools menu and the Log both open, in a window of `shape`: the panels sit
/// at the window's edges at their widths, the table fills what is between them, nothing overlaps,
/// the mats are no wider than `closed` (their width with both panels closed), and the margins keep
/// their least width. Returns how many cards of a hand of 9 or more it checked.
fn check_open_panels(app: &mut App, shape: Shape, closed: f32, at: &str) -> usize {
    let scale = shape.scale();
    let window = shape.rect();
    let (tools, side, table) = (tools_panel(app), side_panel(app), table_rect(app));
    let (left, right) = (rect_of::<LeftMargin>(app), rect_of::<RightMargin>(app));
    let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
    let banner = rect_of::<Banner>(app);
    let want = |r: Rect, width: f32, name: &str| {
        assert!(
            (r.width() - (width * scale).round()).abs() <= 1.0,
            "{at}: {name} is {} wide, want {width} grown by {scale}",
            r.width()
        );
        assert!(
            (r.height() - window.height()).abs() <= 1.0,
            "{at}: {name} {r:?} is as tall as the window {window:?}"
        );
    };
    want(tools, TOOLS_PANEL, "the tools menu");
    want(side, SIDE_PANEL, "the side panel");
    assert!(
        tools.min.x.abs() <= 0.5 && (side.max.x - window.max.x).abs() <= 0.5,
        "{at}: the panels {tools:?} {side:?} sit at the window's edges {window:?}"
    );
    assert!(
        (table.min.x - tools.max.x).abs() <= 0.5 && (table.max.x - side.min.x).abs() <= 0.5,
        "{at}: the table {table:?} fills what is between {tools:?} and {side:?}"
    );
    for (name, a, b) in [
        ("the tools menu and the table", tools, table),
        ("the table and the side panel", table, side),
        ("the tools menu and the side panel", tools, side),
        ("the tools menu and a mat", tools, bots.union(mine)),
        ("a mat and the side panel", bots.union(mine), side),
        ("the tools menu and the banner", tools, banner),
        ("the banner and the side panel", banner, side),
        ("the left margin and the side panel", left, side),
        ("the tools menu and the right margin", tools, right),
        ("the tools menu and the left margin", tools, left),
        ("the right margin and the side panel", right, side),
        ("the left margin and the bot's mat", left, bots),
        ("the left margin and my mat", left, mine),
        ("the right margin and the bot's mat", right, bots),
        ("the right margin and my mat", right, mine),
        ("the left margin and the banner", left, banner),
        ("the right margin and the banner", right, banner),
    ] {
        assert!(!overlap(a, b), "{at}: {name} overlap: {a:?} {b:?}");
    }
    for (name, r) in [("the left margin", left), ("the right margin", right)] {
        assert!(inside(table, r), "{at}: {name} {r:?} lies in the table {table:?}");
    }
    for (name, r) in [("the bot's mat", bots), ("my mat", mine), ("the banner", banner)] {
        assert!(inside(table, r), "{at}: {name} {r:?} lies in the table {table:?}");
        assert!(
            r.width() <= closed + 0.5,
            "{at}: {name} is {} wide, wider than with the panels closed ({closed})",
            r.width()
        );
    }
    let least = MARGIN_MIN * scale - 0.5;
    assert!(
        left.width() >= least && right.width() >= least,
        "{at}: the margins are {} and {} wide, want {least}",
        left.width(),
        right.width()
    );
    let board = play(app).session.board(false);
    if board.me.hand.len() < 9 {
        return 0;
    }
    let mut checked = 0;
    for row in hand_rows(app) {
        let boxes: Vec<Entity> = row.iter().map(|c| c.0).collect();
        for (i, strip) in strips(app, &boxes, false).into_iter().enumerate() {
            assert!(
                strip >= LEAST_SHOWN * scale - 0.5,
                "{at}: card {i} of a row of {} in a hand of {} shows {strip}",
                row.len(),
                board.me.hand.len()
            );
            checked += 1;
        }
        for card in &row {
            assert!(inside(left, card.3), "{at}: a hand card {:?} is in {left:?}", card.3);
        }
    }
    checked
}

/// Ruling R57 (Review Focus 3): open panels never cover the table. At 1280×800 with the tools menu
/// and the Log both open, the menu sits at the left edge, the side panel at the right, the table
/// between them with its margins, mats and banner, and none of them overlap. The mats are no
/// wider than with both panels closed, and a hand of 9 or more still shows every card at least
/// `LEAST_SHOWN` wide.
#[test]
fn open_panels_shrink_the_table_and_cover_nothing() {
    let dir = TempDir::new("open-panels");
    let mut app = built(&dir.0, |_| {}, |s| s.hand(Seat::P0, &[FILLER; 2]));
    let closed = mat(&mut app, Whose::Mine).width();
    let table = table_rect(&mut app).width();
    assert!(table >= 1279.5, "with both panels closed the table is {table} wide");
    open_panels(&mut app);
    check_open_panels(&mut app, SMALLEST, closed, "a built position");
    let narrower = table_rect(&mut app).width();
    assert!(
        (narrower - (1280.0 - TOOLS_PANEL - SIDE_PANEL)).abs() <= 1.5,
        "the table is the window less both panels: {narrower}"
    );

    let mut hands = 0;
    walk(&GAMES, |app| {
        if !play(app).tools_open {
            open_panels(app);
        }
        let at = format!("move {}", serial(app));
        hands += check_open_panels(app, SMALLEST, closed, &at);
    });
    // Ten cards in hand with both panels open: the narrowest left margin.
    let mut app = built(&dir.0, |_| {}, |s| s.hand(Seat::P0, &[FILLER; 10]));
    open_panels(&mut app);
    hands += check_open_panels(&mut app, SMALLEST, closed, "ten cards in hand");
    assert!(hands >= 10, "{hands} cards of a hand of 9 or more checked");
}

/// Ruling R55: a step longer than two lines scrolls inside the banner. The words of a built search
/// position are made longer than their area, which cuts them: the area lies inside the banner, a
/// scrollbar targets it, its content overflows it, and nothing of the banner spills onto a mat.
#[test]
fn a_long_step_scrolls_inside_the_banner() {
    let dir = TempDir::new("long-step");
    let mut app = searching(&dir.0, 5, |app| {
        app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    });
    let step = one::<StepText>(&mut app);
    let long = "Cross Guild's effect, step 3 of 4: add up to 1 {Cross Guild} type card to your hand \
                from the cards you're looking at, then look at the cards again and again until \
                every one of them has been read to the very end, which takes a good many words."
        .to_owned();
    app.world_mut().get_mut::<Text>(step).expect("text").0 = long;
    updates(&mut app, 2);
    let banner_entity = one::<Banner>(&mut app);
    let banner = rect(&app, banner_entity);
    let words = one::<PromptLines>(&mut app);
    let area = words_area(&app, words);
    let node = app.world().get::<ComputedNode>(area).expect("laid out");
    assert!(
        node.content_size().y > node.size().y + 1.0,
        "the words {:?} overflow their area {:?}",
        node.content_size(),
        node.size()
    );
    assert!(inside(banner, rect(&app, area)), "the area lies in the banner");
    assert_eq!(
        app.world().get::<Node>(area).expect("a node").overflow.y,
        OverflowAxis::Scroll,
        "the area scrolls what it cuts"
    );
    let mut q = app.world_mut().query::<&bevy::ui_widgets::Scrollbar>();
    assert!(
        q.iter(app.world()).any(|b| b.target == area),
        "a scrollbar targets the words"
    );
    let all = entities::<With<ComputedNode>>(&mut app);
    let (bots, mine) = (mat(&mut app, Whose::Bots), mat(&mut app, Whose::Mine));
    for e in all.into_iter().filter(|&e| under(&app, e, banner_entity)) {
        let v = visible(&app, e);
        assert!(
            inside(banner, v) && !overlap(v, bots) && !overlap(v, mine),
            "a node of the banner shows at {v:?}, outside {banner:?}"
        );
    }
    // At a search the window covers the banner (ruling R59), which keeps its words but none of the
    // moment's buttons.
    let window = one::<PopUpWindow>(&mut app);
    let z = |app: &App, e| app.world().get::<GlobalZIndex>(e).expect("a z index").0;
    assert_eq!(z(&app, banner_entity), 3, "the banner is at 3");
    assert_eq!(z(&app, window), 4, "the window is at 4");
    assert!(
        entities::<With<OptionButton>>(&mut app)
            .into_iter()
            .all(|b| !under(&app, b, banner_entity)),
        "the banner has no option buttons while the window is up"
    );
}

/// A table with Life of three cards for each seat, my top Life card face up.
fn face_up_life_game(db: std::sync::Arc<optcg_cards::CardDb>) -> optcg_core::state::Game {
    use optcg_core::ids::ZoneKind;
    use optcg_core::import::{Table, TableCard, TableStep, import_table};
    use optcg_core::state::DonCounts;
    let idx = |id: &str| db.idx(id).expect("a card of the database");
    let card = |uid: Uid, id: &str, seat: Seat, zone: ZoneKind, face_up: bool| TableCard {
        uid,
        card: idx(id),
        owner: seat,
        zone,
        rested: false,
        face_up,
        don: 0,
        sick: false,
        silenced: false,
    };
    let mut cards = Vec::new();
    for (seat, sign) in [(Seat::P0, 1), (Seat::P1, -1)] {
        let leader = LEADERS[seat.index()];
        cards.push(card(sign, leader, seat, ZoneKind::Leader, false));
        for n in 0..5 {
            let uid = sign * (10 + n);
            cards.push(card(uid, FILLER, seat, ZoneKind::Deck, false));
        }
        for n in 0..3 {
            let uid = sign * (100 + n);
            let up = seat == Seat::P0 && n == 0;
            cards.push(card(uid, FILLER, seat, ZoneKind::Life, up));
        }
    }
    let don = DonCounts {
        deck: 10,
        active: 0,
        rested: 0,
    };
    let table = Table {
        cards,
        don: [don, don],
        turn: 3,
        turn_player: Seat::P0,
        step: TableStep::Main,
        counter_amount: 0,
    };
    import_table(db, table, 0).expect("the table is whole")
}

/// A click on a face-up Life card reads it (ruling R56, over R26's hover): it has no uid and no
/// moves, like a card of the trash. Under real picking.
#[test]
fn a_click_on_a_face_up_life_card_reads_it() {
    let dir = TempDir::new("life-read");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    let db = app.world().resource::<optcg_app::Library>().db.clone();
    play_mut(&mut app).session = Session::around(face_up_life_game(db), Seat::P0);
    play_mut(&mut app).speed = BotSpeed::Step;
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    let mut q = app.world_mut().query::<(Entity, &LifeCard, &CardNode)>();
    let up: Vec<(Entity, CardIdx)> = q
        .iter(app.world())
        .filter(|(_, l, _)| l.face_up)
        .map(|(e, _, c)| (e, c.card))
        .collect();
    assert_eq!(up.len(), 1, "one face-up Life card is drawn");
    let (life, card) = up[0];
    let at = rect(&app, life).center();
    assert!(reaches(&mut app, at, life), "the mouse at {at} is over it");
    click_at(&mut app, at);
    assert_eq!(
        play(&app).reading,
        Some(optcg_app::Pointed { card, uid: None }),
        "a click reads it"
    );
}

/// A click on a put-back card reads it; a drag, which ends in a click too, doesn't.
#[test]
fn a_click_on_a_put_back_card_reads_it_but_a_drag_doesnt() {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    let dir = TempDir::new("put-back-read");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).session = put_back_session(&app);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    let row = put_back_slots(&mut app);
    assert!(row.len() >= 3, "a put-back of three or more");
    let (first, uid) = (row[0].0, row[0].1);
    let at = rect(&app, first).center();
    assert!(reaches(&mut app, at, first), "the mouse is over the card");
    click_at(&mut app, at);
    let reading = play(&app).reading.expect("a click reads it");
    assert_eq!(reading.uid, Some(uid));
    send(&mut app, UiCommand::CloseReader);
    updates(&mut app, 3);

    // A drag: press on the card, move to the third card's place, let go.
    let row = put_back_slots(&mut app);
    let (from, to) = (rect(&app, row[0].0).center(), rect(&app, row[2].0).center());
    reaches(&mut app, from, row[0].0);
    mouse(&mut app, from, PointerAction::Press(PointerButton::Primary));
    for step in 1..=4 {
        let at = from.lerp(to, step as f32 / 4.0);
        mouse(&mut app, at, PointerAction::Move { delta: (to - from) / 4.0 });
    }
    mouse(&mut app, to, PointerAction::Release(PointerButton::Primary));
    updates(&mut app, 3);
    assert_eq!(play(&app).reading, None, "a drag reads nothing");
    assert!(
        entities::<With<optcg_app::CardReader>>(&mut app).is_empty(),
        "no reader after a drag"
    );
}

/// A press, a move of a point and a release is a click, not a drag: it reads the card.
#[test]
fn a_click_that_slips_a_point_still_reads_a_put_back_card() {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    let dir = TempDir::new("put-back-slip");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).session = put_back_session(&app);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    let row = put_back_slots(&mut app);
    let (first, uid) = (row[0].0, row[0].1);
    let at = rect(&app, first).center();
    assert!(reaches(&mut app, at, first), "the mouse is over the card");
    let slip = Vec2::new(1.0, 0.0);
    mouse(&mut app, at, PointerAction::Press(PointerButton::Primary));
    mouse(&mut app, at + slip, PointerAction::Move { delta: slip });
    mouse(&mut app, at + slip, PointerAction::Release(PointerButton::Primary));
    updates(&mut app, 3);
    let reading = play(&app).reading.expect("a click that slips a point reads it");
    assert_eq!(reading.uid, Some(uid));
}

/// Ruling R57: the tools button is at the top left of the left margin with the turn chip beside it,
/// and the Log button at the top right of the right margin, in every window the tests walk, with
/// the panels closed and open.
#[test]
fn the_buttons_sit_at_the_top_corners() {
    use optcg_app::{LogButton, ToolsButton, TurnChip};
    let mut checked = 0;
    for shape in std::iter::once(SMALLEST).chain(OTHER_SHAPES) {
        for open in [false, true] {
            walk_in(shape, &GAMES[..1], |app| {
                if open && !play(app).tools_open {
                    open_panels(app);
                }
                let at = format!("{:?} open {open} move {}", shape.0, serial(app));
                let (left, right) = (rect_of::<LeftMargin>(app), rect_of::<RightMargin>(app));
                let (tools, chip) = (rect_of::<ToolsButton>(app), rect_of::<TurnChip>(app));
                let log = rect_of::<LogButton>(app);
                assert!(inside(left, tools) && inside(left, chip), "{at}: in the left margin");
                assert!(inside(right, log), "{at}: the Log button {log:?} is in {right:?}");
                assert!(tools.min.y - left.min.y <= 8.0, "{at}: the tools button is at the top");
                assert!(tools.min.x - left.min.x <= 8.0, "{at}: and at the left");
                // In a margin at its least width (180) the chip wraps under the button.
                let beside = (chip.center().y - tools.center().y).abs() <= 6.0 && chip.min.x >= tools.max.x;
                assert!(
                    beside || chip.min.y >= tools.max.y,
                    "{at}: the chip {chip:?} is beside the button {tools:?}"
                );
                assert!(log.min.y - right.min.y <= 8.0, "{at}: the Log button is at the top");
                assert!(right.max.x - log.max.x <= 8.0, "{at}: and at the right");
                checked += 1;
            });
        }
    }
    assert!(checked > 400, "{checked} positions checked");
}

/// My card `uid` as drawn on the table or in my hand: not the banner's copy of it.
fn my_card_box(app: &mut App, uid: Uid) -> Entity {
    let banner = entities::<With<BannerCard>>(app);
    let found: Vec<Entity> = entities::<With<CardNode>>(app)
        .into_iter()
        .filter(|&e| app.world().get::<CardNode>(e).is_some_and(|c| c.uid == Some(uid)))
        .collect();
    found
        .into_iter()
        .find(|e| !banner.contains(e))
        .expect("the card is drawn on the table or in my hand")
}

/// What lies in the margin's room, and the spot is checked against: cards, buttons, words and
/// counts.
type Shown = Or<(
    With<CardNode>,
    With<bevy::ui_widgets::Button>,
    With<Text>,
    With<CostDon>,
    With<LifeCard>,
    With<DeckPile>,
    With<DonDeckPile>,
    With<TuckedDon>,
)>;

/// The one spot that is filled: it lies in the window, in the right margin and over no open panel,
/// and over no card, count, word or button but its own (ruling R72). Returns its rectangle.
fn check_spot(app: &mut App, window: Rect, tools: bool, log: bool, at: &str) -> Rect {
    let spots = entities::<With<MoveSpot>>(app);
    assert_eq!(spots.len(), 1, "{at}: one spot fills");
    let spot = spots[0];
    let m = rect(app, spot);
    assert!(inside(window, m), "{at}: the spot {m:?} is inside the window {window:?}");
    let margin = rect_of::<RightMargin>(app);
    assert!(inside(margin, m), "{at}: the spot {m:?} is inside the right margin {margin:?}");
    if tools {
        let panel = tools_panel(app);
        assert!(!overlap(m, panel), "{at}: the spot {m:?} is over the tools menu {panel:?}");
    }
    if log {
        let panel = side_panel(app);
        assert!(!overlap(m, panel), "{at}: the spot {m:?} is over the side panel {panel:?}");
    }
    for e in entities::<Shown>(app) {
        if under(app, e, spot) {
            continue;
        }
        let r = visible(app, e);
        assert!(
            r.is_empty() || !overlap(m, r),
            "{at}: the spot {m:?} covers {:?} at {r:?}",
            texts_under(app, e)
        );
    }
    m
}

/// Fills the spot of each of my cards that has moves, on the table and in my hand (or only my
/// rightmost Character's when `rightmost`), one at a time, and checks it with `check_spot`.
/// Returns how many it filled.
fn check_spots_of(
    app: &mut App,
    window: Rect,
    tools: bool,
    log: bool,
    at: &str,
    rightmost: bool,
) -> usize {
    let me = play(app).session.board(false).me;
    let uids: Vec<Uid> = if rightmost {
        let mut fifth: Vec<(f32, Uid)> = me
            .characters
            .iter()
            .filter(|b| b.actionable)
            .filter_map(|b| Some((mat_box(app, b.uid?).min.x, b.uid?)))
            .collect();
        fifth.sort_by(|a, b| a.0.total_cmp(&b.0));
        fifth.last().map(|&(_, u)| u).into_iter().collect()
    } else {
        std::iter::once(&me.leader)
            .chain(&me.characters)
            .chain(&me.stage)
            .chain(&me.hand)
            .filter(|b| b.actionable)
            .filter_map(|b| b.uid)
            .collect()
    };
    let mut opened = 0;
    for uid in uids {
        let card = my_card_box(app, uid);
        activate(app, card);
        check_spot(app, window, tools, log, at);
        opened += 1;
        send(app, UiCommand::Deselect);
        updates(app, 2);
    }
    opened
}

/// Ruling R72, over every card of mine with moves, at 1280×800: its spot is in the window and
/// over no open panel, with five upright Characters on the mat and over walked games.
#[test]
fn the_spot_of_every_card_stays_in_the_window() {
    let dir = TempDir::new("mat-spots");
    for (tools, log) in [(true, false), (false, true), (true, true), (false, false)] {
        let at = format!("tools {tools}, log {log}");
        let mut app = built(&dir.0, |_| {}, |s| {
            s.field(Seat::P0, &[FILLER; 5]).hand(Seat::P0, &[FILLER; 2])
        });
        if tools {
            send(&mut app, UiCommand::ToggleTools);
        }
        if log {
            send(&mut app, UiCommand::ToggleLog);
        }
        updates(&mut app, 3);
        let board = play(&app).session.board(false);
        assert_eq!(board.me.characters.len(), 5, "five Characters");
        let built_spots = check_spots_of(&mut app, WINDOW, tools, log, &at, false);
        assert!(built_spots >= 5, "{at}: {built_spots} spots filled in the built position");
        let (mut walked, mut walked_spots) = (0, 0);
        walk(&GAMES, |app| {
            if (play(app).tools_open, play(app).log_open) != (tools, log) {
                if tools != play(app).tools_open {
                    send(app, UiCommand::ToggleTools);
                }
                if log != play(app).log_open {
                    send(app, UiCommand::ToggleLog);
                }
                updates(app, 3);
            }
            let me = play(app).session.board(false).me;
            let has_moves = me.characters.iter().chain([&me.leader]).any(|b| b.actionable);
            if walked < 12 && me.characters.len() >= 2 && has_moves {
                walked_spots += check_spots_of(app, WINDOW, tools, log, &at, false);
                walked += 1;
            }
        });
        assert!(
            walked >= 3 && walked_spots >= 3,
            "{at}: walked {walked} positions, {walked_spots} spots from them"
        );
    }
}

/// Ruling R72: the spot covers nothing, at 1280×800 with both panels open and closed and the bot
/// holding 10 cards: no card, count or button, of either mat, either hand or the margins.
#[test]
fn the_spot_covers_nothing() {
    let dir = TempDir::new("spot-covers");
    for (tools, log) in [(false, false), (true, false), (false, true), (true, true)] {
        for rested in [true, false] {
            let at = format!("tools {tools}, log {log}, rested {rested}");
            let mut app = built(&dir.0, |_| {}, |s| {
                let s = if rested {
                    s.rested_field(Seat::P0, &[BLOCKER; 5])
                } else {
                    s.field(Seat::P0, &[BLOCKER; 5])
                };
                s.hand(Seat::P1, &[FILLER; 10]).don(Seat::P0, 1, 0, 9)
            });
            if tools {
                send(&mut app, UiCommand::ToggleTools);
            }
            if log {
                send(&mut app, UiCommand::ToggleLog);
            }
            updates(&mut app, 3);
            assert_eq!(play(&app).session.board(false).opp.hand_count, 10, "{at}");
            let opened = check_spots_of(&mut app, WINDOW, tools, log, &at, false);
            assert!(opened >= 5, "{at}: {opened} spots checked");
        }
    }
}

/// Ruling R72: at 1280×1000, 1280×1024, 1600×900 and 1280×800 with the panels open, the spot of
/// every card of mine with moves lies in the window, in the right margin, over no panel, and
/// over nothing else, with five Blockers, rested (with a Give DON move) and upright.
#[test]
fn the_spot_fits_every_window() {
    let dir = TempDir::new("wide-spots");
    let cases = [
        (OTHER_SHAPES[0], true, false),
        (OTHER_SHAPES[1], true, false),
        (OTHER_SHAPES[2], true, true),
        (SMALLEST, false, true),
        (SMALLEST, true, true),
    ];
    for (shape, tools, log) in cases {
        for rested in [true, false] {
            let at = format!("{:?}, tools {tools}, log {log}, rested {rested}", shape.0);
            let mut app = built_in(&dir.0, shape, |_| {}, |s| {
                if rested {
                    s.rested_field(Seat::P0, &[BLOCKER; 5]).don(Seat::P0, 1, 0, 9)
                } else {
                    s.field(Seat::P0, &[BLOCKER; 5]).don(Seat::P0, 1, 0, 9)
                }
            });
            if tools {
                send(&mut app, UiCommand::ToggleTools);
            }
            if log {
                send(&mut app, UiCommand::ToggleLog);
            }
            updates(&mut app, 3);
            let board = play(&app).session.board(false);
            assert_eq!(board.me.characters.len(), 5, "{at}: five Characters");
            let opened = check_spots_of(&mut app, shape.rect(), tools, log, &at, false);
            assert!(opened >= 5, "{at}: {opened} spots filled");
            let rightmost = check_spots_of(&mut app, shape.rect(), tools, log, &at, true);
            assert_eq!(rightmost, 1, "{at}");
        }
    }
}

/// The first move button of the spot, top to bottom: a move's button, or the DON!! picker's row.
fn first_move(app: &mut App) -> Rect {
    fn walk_down(app: &App, at: Entity) -> Option<Entity> {
        let w = app.world();
        if w.get::<OptionButton>(at).is_some() || w.get::<optcg_app::DonPicker>(at).is_some() {
            return Some(at);
        }
        w.get::<Children>(at)?.iter().find_map(|k| walk_down(app, k))
    }
    let spot = one::<MoveSpot>(app);
    let first = walk_down(app, spot).expect("the spot holds a move");
    rect(app, first)
}

/// Ruling R72: the spot never moves. At 1280×800 the first move is in the same place for a hand
/// card, a Leader, a Character, a Stage and an Event, in a Main Phase and in decisions with no
/// End turn, and the spot's top, bottom and width are the same too.
#[test]
fn the_spot_never_moves() {
    let dir = TempDir::new("spot-fixed");
    let mut app = activate_board(&dir.0, |_| {});
    let board = play(&app).session.board(false);
    let event = app.world().resource::<optcg_app::Library>().db.idx(MAIN_EVENT).expect("Event");
    let luffy = app.world().resource::<optcg_app::Library>().db.idx(ACT_CHARACTER).expect("Luffy");
    let mut cards = vec![
        ("Leader", board.me.leader.uid),
        ("Character", board.me.characters.iter().find(|b| b.card == luffy).and_then(|b| b.uid)),
        ("Stage", board.me.stage.first().and_then(|b| b.uid)),
        ("hand Character", board.me.hand.iter().find(|b| b.card == luffy).and_then(|b| b.uid)),
        ("Event", board.me.hand.iter().find(|b| b.card == event).and_then(|b| b.uid)),
    ];
    let mut seen: Vec<(String, Rect, Rect)> = Vec::new();
    for (what, uid) in cards.drain(..) {
        let uid = uid.unwrap_or_else(|| panic!("a {what} of mine"));
        let card = my_card_box(&mut app, uid);
        activate(&mut app, card);
        let (first, spot) = (first_move(&mut app), rect_of::<MoveSpot>(&mut app));
        seen.push((format!("{what}, End turn offered"), first, spot));
        send(&mut app, UiCommand::Deselect);
        updates(&mut app, 2);
    }
    let (_, first0, spot0) = seen[0].clone();
    // Decisions where End turn isn't offered: a block, a counter, a trigger.
    let (mut without_end_turn, mut with) = (0, 0);
    walk(&GAMES, |app| {
        let board = play(app).session.board(false);
        if play(app).session.waiting() != Waiting::Me || board.arrange.is_some() || board.many.is_some() {
            return;
        }
        let end = board_end_turn(app).is_some();
        let me = board.me;
        let found = std::iter::once(&me.leader)
            .chain(&me.characters)
            .chain(&me.stage)
            .chain(&me.hand)
            .find(|b| b.actionable)
            .and_then(|b| b.uid);
        let Some(uid) = found else { return };
        let card = my_card_box(app, uid);
        activate(app, card);
        if entities::<With<MoveSpot>>(app).len() == 1 {
            let (first, spot) = (first_move(app), rect_of::<MoveSpot>(app));
            seen.push((format!("move {}, End turn {end}", serial(app)), first, spot));
            if end {
                with += 1;
            } else {
                without_end_turn += 1;
            }
        }
        send(app, UiCommand::Deselect);
        updates(app, 2);
    });
    assert!(without_end_turn > 0, "decisions with no End turn came up ({with} with)");
    assert!(with > 5, "decisions with End turn came up ({with})");
    for (what, first, spot) in seen {
        assert!(
            (first.min - first0.min).abs().max_element() <= 0.5,
            "{what}: the first move is at {first:?}, not at {first0:?}"
        );
        assert!(
            (spot.min - spot0.min).abs().max_element() <= 0.5
                && (spot.max - spot0.max).abs().max_element() <= 0.5,
            "{what}: the spot is at {spot:?}, not at {spot0:?}"
        );
    }
}

/// Ruling R72: the spot's top is level with the top of my mat and its bottom is right above End
/// turn's place, whether End turn is offered, the bot decides, or a hidden window's bar is there
/// instead. The spot's area is there, and empty, when no card is selected.
#[test]
fn the_spot_is_level_with_my_mat_and_ends_above_end_turn() {
    let dir = TempDir::new("spot-level");
    for shape in [SMALLEST].into_iter().chain(OTHER_SHAPES) {
        for (tools, log) in [(false, false), (true, true)] {
            let at = format!("{:?}, tools {tools}, log {log}", shape.0);
            let mut app = layout_app_sized(&dir.0, shape.0);
            let setup = setup(&app, First::Me, 1);
            send(&mut app, UiCommand::Start(setup));
            updates(&mut app, 2);
            activate_position(&mut app);
            if tools {
                send(&mut app, UiCommand::ToggleTools);
            }
            if log {
                send(&mut app, UiCommand::ToggleLog);
            }
            updates(&mut app, 3);
            let area = rect_of::<optcg_app::SpotArea>(&mut app);
            let mine = mat(&mut app, Whose::Mine);
            let end = board_end_turn(&mut app).expect("End turn");
            let end = rect(&app, end);
            assert!(
                (area.min.y - mine.min.y).abs() <= 1.0,
                "{at}: the spot's top {} is level with my mat's {}",
                area.min.y,
                mine.min.y
            );
            let gap = end.min.y - area.max.y;
            assert!(
                (0.0..=8.0 * shape.scale()).contains(&gap),
                "{at}: the spot {area:?} ends {gap} above End turn {end:?}"
            );
            let margin = rect_of::<RightMargin>(&mut app);
            assert!(inside(margin, area), "{at}: {area:?} in {margin:?}");
            assert!(
                (area.width() - margin.width()).abs() <= 8.0 * shape.scale() + 1.0,
                "{at}: the spot is as wide as the margin: {area:?} {margin:?}"
            );
            assert!(entities::<With<MoveSpot>>(&mut app).is_empty(), "{at}: nothing selected, no frame");
            // The frame fills the area.
            let leader = play(&app).session.board(false).me.leader.uid.expect("a uid");
            let card = my_card_box(&mut app, leader);
            activate(&mut app, card);
            let frame = rect_of::<MoveSpot>(&mut app);
            assert!(
                near(frame.min, area.min) && near(frame.max, area.max),
                "{at}: the frame {frame:?} fills the area {area:?}"
            );
            send(&mut app, UiCommand::Deselect);
            updates(&mut app, 2);

            // The bot decides: End turn isn't offered, and the place is kept.
            let index = play(&app).session.options().iter().find(|o| o.action == optcg_core::Action::EndTurn).expect("End turn").index;
            let now = serial(&app);
            send(&mut app, UiCommand::Choose { serial: now, index });
            updates(&mut app, 3);
            assert_eq!(play(&app).session.waiting(), Waiting::Bot, "{at}");
            assert!(board_end_turn(&mut app).is_none(), "{at}: End turn isn't offered");
            let kept = rect_of::<optcg_app::SpotArea>(&mut app);
            assert!(
                near(kept.min, area.min) && near(kept.max, area.max),
                "{at}: the spot's area {kept:?} stays where it was {area:?}"
            );
        }
    }
}

/// Ruling R72: a hidden window's bar takes End turn's place, and the spot's area stays above it,
/// its top where it was.
#[test]
fn a_hidden_windows_bar_takes_end_turns_place_below_the_spot() {
    let dir = TempDir::new("spot-bar");
    for shape in [SMALLEST, OTHER_SHAPES[0]] {
        for hand in [5, 9] {
            let mut app = searching_in(&dir.0, shape, hand, CROSS_GUILD_TOP, pickable);
            let before = rect_of::<optcg_app::SpotArea>(&mut app);
            let button = one::<HideButton>(&mut app);
            activate(&mut app, button);
            let at = format!("{:?}, hand {hand}", shape.0);
            let (area, bar) = (rect_of::<optcg_app::SpotArea>(&mut app), rect_of::<PopUpBar>(&mut app));
            assert!(
                (area.min.y - before.min.y).abs() <= 0.5,
                "{at}: the spot's top is where it was: {area:?} and {before:?}"
            );
            assert!(
                area.max.y <= bar.min.y + 0.5 && bar.min.y - area.max.y <= 8.0 * shape.scale(),
                "{at}: the spot {area:?} is right above the bar {bar:?}"
            );
            assert!(entities::<With<EndTurnButton>>(&mut app).is_empty(), "{at}: no End turn");
        }
    }
}

/// Ruling R72: a name too long for one line is cut with "…", and the spot's first move is still
/// where it is for a short name.
#[test]
fn a_long_name_is_cut_and_stays_on_one_line() {
    let dir = TempDir::new("spot-name");
    for (tools, log) in [(false, false), (true, true)] {
        let mut app = built(&dir.0, |_| {}, |s| {
            s.hand(Seat::P0, &["OP13-116", "ST14-015", "OP17-096", "OP10-059", FILLER])
                .don(Seat::P0, 10, 0, 0)
        });
        if tools {
            send(&mut app, UiCommand::ToggleTools);
        }
        if log {
            send(&mut app, UiCommand::ToggleLog);
        }
        updates(&mut app, 3);
        let board = play(&app).session.board(false);
        let mut cut = 0;
        let mut first_move_at = None;
        for b in board.me.hand.iter().filter(|b| b.actionable) {
            let card = my_card_box(&mut app, b.uid.expect("a uid"));
            activate(&mut app, card);
            updates(&mut app, 4);
            let spot = one::<MoveSpot>(&mut app);
            let name = entities::<With<optcg_app::SpotName>>(&mut app)[0];
            let (r, frame) = (rect(&app, name), rect(&app, spot));
            let shown = app.world().get::<Text>(name).expect("text").0.clone();
            assert!(
                r.max.x <= frame.max.x - 3.0 && r.min.x >= frame.min.x,
                "{}: the name {r:?} stays in the spot {frame:?}",
                b.name
            );
            assert!(r.height() < 20.0, "{}: the name is on one line, {} tall", b.name, r.height());
            // A name is cut where it doesn't fit: a printed name made of dots ("Fo...llow...Me...") is narrow
            // and may stay whole at more than 24 characters, and then it fits (asserted above).
            if shown.ends_with('\u{2026}') {
                assert!(b.name.chars().count() > 24, "{}: cut as {shown:?}", b.name);
                assert!(shown.chars().count() < b.name.chars().count());
                cut += 1;
            } else {
                assert_eq!(shown, b.name, "a name that isn't cut is whole");
            }
            let first = first_move(&mut app).min;
            assert!(first_move_at.is_none_or(|f: Vec2| (f - first).abs().max_element() <= 0.5));
            first_move_at = Some(first);
            send(&mut app, UiCommand::Deselect);
            updates(&mut app, 2);
        }
        assert!(cut >= 1, "tools {tools}, log {log}: {cut} long names came up");
    }
}

/// The window becomes `size` points, as a resize does: nothing is redrawn but the layout.
fn resize_window(app: &mut App, size: UVec2) {
    let mut q = app.world_mut().query::<(&mut Camera, &mut bevy::camera::RenderTarget)>();
    for (mut camera, mut target) in q.iter_mut(app.world_mut()) {
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: size,
            scale_factor: 1.0,
        });
        *target = bevy::camera::RenderTarget::None { size };
    }
    updates(app, 8);
}

/// Ruling R72: the name follows the window while the spot stays filled. Cut in a narrow window,
/// whole in a wide one, and cut again when the window narrows, with no redraw in between.
#[test]
fn the_name_follows_a_window_resize() {
    let dir = TempDir::new("spot-name-resize");
    let mut app = built(&dir.0, pickable, |s| {
        s.hand(Seat::P0, &["OP13-116", "ST14-015", "OP17-096", "OP10-059", FILLER])
            .don(Seat::P0, 10, 0, 0)
    });
    let board = play(&app).session.board(false);
    let long = board
        .me
        .hand
        .iter()
        .filter(|b| b.actionable)
        .max_by_key(|b| b.name.chars().count())
        .expect("a card with moves in hand");
    let (uid, full) = (long.uid.expect("a uid"), long.name.clone());
    assert!(full.chars().count() > 24, "{full} is a long name");
    let card = my_card_box(&mut app, uid);
    activate(&mut app, card);
    updates(&mut app, 4);
    let serial = play(&app).session.serial();
    for (width, whole) in [(1280, false), (2400, true), (1280, false), (1900, true), (1300, false)] {
        resize_window(&mut app, UVec2::new(width, 800));
        let name = entities::<With<optcg_app::SpotName>>(&mut app)[0];
        let spot = one::<MoveSpot>(&mut app);
        let (r, frame) = (rect(&app, name), rect(&app, spot));
        let shown = app.world().get::<Text>(name).expect("text").0.clone();
        let at = format!("{width} wide, the spot {} wide, the name reads {shown:?}", frame.width());
        assert_eq!(play(&app).session.serial(), serial);
        assert!(r.min.x >= frame.min.x && r.max.x <= frame.max.x - 3.0, "{at}: the name {r:?} is in {frame:?}");
        assert!(r.height() < 20.0, "{at}: one line");
        if whole {
            assert_eq!(shown, full, "{at}: whole when it fits");
        } else {
            assert!(shown.ends_with('\u{2026}'), "{at}: cut when it doesn't fit");
        }
    }
}

/// Ruling R72: the DON!! row is − [Give N DON!!] +, as wide as the other buttons, with the count
/// only in the button's words. "Give 10 DON!!" fits on one line at 180 points, with both panels
/// open.
#[test]
fn give_10_don_fits_on_one_line_in_the_spot() {
    let dir = TempDir::new("spot-don");
    for (tools, log) in [(true, true), (false, false)] {
        let mut app = built(&dir.0, pickable, |s| s.field(Seat::P0, &[BLOCKER; 2]).don(Seat::P0, 10, 0, 0));
        if tools {
            send(&mut app, UiCommand::ToggleTools);
        }
        if log {
            send(&mut app, UiCommand::ToggleLog);
        }
        updates(&mut app, 3);
        let at = format!("tools {tools}, log {log}");
        let leader = play(&app).session.board(false).me.leader.uid.expect("a uid");
        let card = my_card_box(&mut app, leader);
        activate(&mut app, card);
        let picker = one::<optcg_app::DonPicker>(&mut app);
        let (minus, plus) = (one::<optcg_app::DonMinus>(&mut app), one::<optcg_app::DonPlus>(&mut app));
        for _ in 0..9 {
            activate(&mut app, plus);
        }
        updates(&mut app, 3);
        let give = one::<optcg_app::DonGive>(&mut app);
        assert_eq!(texts_under(&mut app, give), vec!["Give 10 DON!!".to_owned()], "{at}");
        let (row, g, m, p) = (rect(&app, picker), rect(&app, give), rect(&app, minus), rect(&app, plus));
        let spot = one::<MoveSpot>(&mut app);
        let read = button_in(&mut app, spot, "Read card");
        let other = rect(&app, read);
        assert!(
            (row.width() - other.width()).abs() <= 1.0,
            "{at}: the row {row:?} is as wide as the other buttons {other:?}"
        );
        assert!(m.max.x <= g.min.x + 0.5 && g.max.x <= p.min.x + 0.5, "{at}: {m:?} {g:?} {p:?}");
        assert!(
            (g.height() - other.height()).abs() <= 1.0,
            "{at}: the give button is {} tall, one line like the others ({})",
            g.height(),
            other.height()
        );
        let words = entities::<With<Text>>(&mut app)
            .into_iter()
            .find(|&e| under(&app, e, give))
            .expect("its words");
        assert!(rect(&app, words).height() < 18.0, "{at}: one line");
        for _ in 0..9 {
            activate(&mut app, minus);
        }
        assert_eq!(texts_under(&mut app, give), vec!["Give 1 DON!!".to_owned()], "{at}");
        assert!(reaches(&mut app, g.center(), give), "{at}: the give button is reached");
    }
}

/// Ruling R72: a click that misses a button but lands in the spot (its frame, its name, a grey
/// line, the room below) leaves it filled; a click on another card switches to it; a click
/// elsewhere on the table empties it.
#[test]
fn a_click_inside_the_spot_that_misses_a_button_keeps_it() {
    let dir = TempDir::new("spot-click");
    let mut app = activate_board(&dir.0, pickable);
    let board = play(&app).session.board(false);
    let leader = board.me.leader.uid.expect("a uid");
    let stage = board.me.stage.first().and_then(|b| b.uid).expect("Loguetown");
    let card = my_card_box(&mut app, leader);
    let at = point_on(&mut app, card);
    click_at(&mut app, at);
    assert_eq!(play(&app).selected, Some(leader), "a click on the card fills the spot");
    let spot = one::<MoveSpot>(&mut app);
    let frame = rect(&app, spot);
    let name = entities::<With<optcg_app::SpotName>>(&mut app)[0];
    let name = rect(&app, name);
    let read = button_in(&mut app, spot, "Read card");
    let below = rect(&app, read);
    for (what, p) in [
        ("its name", name.center()),
        ("the room under its buttons", Vec2::new(frame.center().x, frame.max.y - 6.0)),
        ("its frame's edge", Vec2::new(frame.min.x + 1.5, frame.center().y)),
        ("between buttons", Vec2::new(below.center().x, below.min.y - 1.5)),
    ] {
        assert!(reaches(&mut app, p, spot), "{what} at {p:?} is in the spot");
        click_at(&mut app, p);
        assert_eq!(play(&app).selected, Some(leader), "a click on {what} keeps it");
        assert_eq!(entities::<With<MoveSpot>>(&mut app).len(), 1, "{what}");
    }

    let other = my_card_box(&mut app, stage);
    let at = point_on(&mut app, other);
    click_at(&mut app, at);
    assert_eq!(play(&app).selected, Some(stage), "a click on another card switches to it");
    assert_eq!(spots_of(&mut app), vec![stage]);

    let hand = rect_of::<MyHand>(&mut app);
    let empty = Vec2::new(hand.min.x + 3.0, hand.min.y - 30.0);
    // The mouse goes there first: a click where it already is would land on the card above.
    mouse(&mut app, empty, bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    let over: Vec<Entity> = under_mouse(&app)
        .into_iter()
        .filter(|&e| {
            let mut at = Some(e);
            std::iter::from_fn(|| {
                let now = at?;
                at = app.world().get::<ChildOf>(now).map(ChildOf::parent);
                Some(now)
            })
            .any(|n| app.world().get::<CardNode>(n).is_some() || app.world().get::<MoveSpot>(n).is_some())
        })
        .collect();
    assert!(over.is_empty(), "{empty:?} is over no card and not the spot");
    click_at(&mut app, empty);
    assert_eq!(play(&app).selected, None, "a click elsewhere empties it");
    assert!(entities::<With<MoveSpot>>(&mut app).is_empty());
}

/// The cards whose spots are filled.
fn spots_of(app: &mut App) -> Vec<Uid> {
    let mut q = app.world_mut().query::<&MoveSpot>();
    q.iter(app.world()).map(|s| s.uid).collect()
}

// A right click under real picking (the press and the release a window sends) must only read a
// face-up card, and must never do what a left click does.

/// A right click at `at`, where the mouse already is.
fn right_click_at(app: &mut App, at: Vec2) {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    mouse(app, at, PointerAction::Press(PointerButton::Secondary));
    mouse(app, at, PointerAction::Release(PointerButton::Secondary));
}

/// The card box drawn for `uid`.
fn box_of(app: &mut App, uid: Uid) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    q.iter(app.world())
        .find(|(_, c)| c.uid == Some(uid))
        .map(|(e, _)| e)
        .expect("a box for the card")
}

/// A point where the mouse is over `target` or a node inside it: boxes overlap and turn.
fn point_on(app: &mut App, target: Entity) -> Vec2 {
    let r = turned(app, target);
    for iy in 1..10 {
        for ix in 1..10 {
            let at = r.min + r.size() * Vec2::new(ix as f32 / 10.0, iy as f32 / 10.0);
            if reaches(app, at, target) {
                return at;
            }
        }
    }
    panic!("no point of {r:?} reaches the box");
}

/// A point where the mouse is over the box of the card `uid`.
fn point_on_card(app: &mut App, uid: Uid) -> Vec2 {
    let card = box_of(app, uid);
    point_on(app, card)
}

/// A right click on a pick card of a step that picks several reads it and leaves the selection
/// alone, whether or not it is already selected; a left click still selects it.
#[test]
fn a_right_click_on_a_pick_card_only_reads_it() {
    let dir = TempDir::new("right-pick");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    alvida_trashes_two(&mut app);
    let board = play(&app).session.board(false);
    let many = board.many.clone().expect("a step that picks two");
    let (a, b) = (many.cards[0], many.cards[1]);

    let at = point_on_card(&mut app, b);
    right_click_at(&mut app, at);
    assert_eq!(
        play(&app).reading.map(|p| p.uid),
        Some(Some(b)),
        "a right click reads it"
    );
    assert!(play(&app).picked().is_empty(), "and selects nothing");
    send(&mut app, UiCommand::CloseReader);
    updates(&mut app, 3);

    // A left click selects a; a right click on it, selected, reads it and keeps it selected.
    let at = point_on_card(&mut app, a);
    click_at(&mut app, at);
    assert_eq!(play(&app).picked(), vec![a], "a left click selects");
    assert_eq!(play(&app).reading, None, "and reads nothing");
    let at = point_on_card(&mut app, a);
    right_click_at(&mut app, at);
    assert_eq!(play(&app).reading.map(|p| p.uid), Some(Some(a)));
    assert_eq!(play(&app).picked(), vec![a], "the selection stays");
}

/// A right click on a card with moves reads it and fills no spot, before or after Esc closes the
/// reader; a left click still fills the spot.
#[test]
fn a_right_click_on_a_card_with_moves_fills_no_spot() {
    let dir = TempDir::new("right-moves");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    app.add_systems(Update, optcg_app::keys);
    let setup = setup(&app, First::Me, 5);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).speed = BotSpeed::Step;
    let uid = to_a_card_with_moves(&mut app, &mut Rng::new(3));
    updates(&mut app, 3);

    let at = point_on_card(&mut app, uid);
    right_click_at(&mut app, at);
    assert_eq!(play(&app).reading.map(|p| p.uid), Some(Some(uid)), "it is read");
    assert!(entities::<With<MoveSpot>>(&mut app).is_empty(), "no spot");
    assert_eq!(play(&app).selected, None);
    press_escape(&mut app);
    updates(&mut app, 3);
    assert_eq!(play(&app).reading, None, "Esc closes the reader");
    assert!(entities::<With<MoveSpot>>(&mut app).is_empty(), "no spot under it");
    assert_eq!(play(&app).selected, None);

    let at = point_on_card(&mut app, uid);
    click_at(&mut app, at);
    assert_eq!(play(&app).selected, Some(uid), "a left click selects it");
    assert_eq!(entities::<With<MoveSpot>>(&mut app).len(), 1, "and fills its spot");
}

/// A right click on the top card of a Trash pile reads it and leaves the look as it was, and a left
/// click on the pile opens it. With the look open the window covers the piles, so the right click
/// that reads is on a card of the window, which leaves the look open too; Close closes it.
#[test]
fn a_right_click_on_the_top_trash_card_leaves_the_look_alone() {
    let dir = TempDir::new("right-trash");
    const POOL: [&str; 3] = ["OP17-045", "OP17-052", "OP17-050"];
    let mut app = built(
        &dir.0,
        |app| {
            pickable(app);
            app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
        },
        |s| s.trash(Seat::P0, &POOL).trash(Seat::P1, &POOL),
    );
    // A redraw replaces the pile and its card, so both are found again each time.
    let top_of = |app: &mut App, whose| {
        let pile = trash_pile(app, whose);
        cards_under(app, pile).pop().expect("a top card").0
    };
    for whose in [Whose::Mine, Whose::Bots] {
        // Closed: a right click on the top card reads it and opens no look.
        let top = top_of(&mut app, whose);
        let at = point_on(&mut app, top);
        right_click_at(&mut app, at);
        assert!(play(&app).reading.is_some(), "{whose:?}: it is read");
        assert!(looks(&mut app).is_empty(), "{whose:?}: and no look opens");
        send(&mut app, UiCommand::CloseReader);
        updates(&mut app, 3);

        // A left click on the pile opens the look.
        let pile = trash_pile(&mut app, whose);
        let at = rect(&app, pile).center();
        assert!(reaches(&mut app, at, pile), "{whose:?}: the mouse is over the pile");
        click_at(&mut app, at);
        let open = looks(&mut app);
        assert_eq!(open.iter().map(|l| l.1).collect::<Vec<_>>(), vec![whose]);

        // Open: a right click on a card of the window reads it, and the look stays.
        let card = look_cards(&mut app, open[0].0)[0].0;
        let at = point_on(&mut app, card);
        right_click_at(&mut app, at);
        assert!(play(&app).reading.is_some(), "{whose:?}: it is read");
        assert_eq!(looks(&mut app).len(), 1, "{whose:?}: the look stays as it was");
        send(&mut app, UiCommand::CloseReader);
        updates(&mut app, 3);

        // Close closes it, by the mouse.
        let window = looks(&mut app)[0].0;
        let close = button_in(&mut app, window, "Close");
        let at = rect(&app, close).center();
        assert!(reaches(&mut app, at, close), "{whose:?}: the mouse is over Close");
        click_at(&mut app, at);
        assert!(looks(&mut app).is_empty(), "{whose:?}: Close closes it");
    }
}

/// The trash look has a button for the other trash, "The bot's trash (n)" in mine and "Your trash
/// (n)" in the bot's, since the window covers both piles. A real click on it switches the look to
/// that trash, whose cards it then shows.
#[test]
fn the_trash_look_switches_by_its_button() {
    let dir = TempDir::new("trash-switch");
    let mut app = built(
        &dir.0,
        |app| {
            pickable(app);
            app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
        },
        |s| {
            s.trash(Seat::P0, &["OP17-045", "OP17-052", "OP17-050"])
                .trash(Seat::P1, &["OP17-045", "OP17-052"])
        },
    );
    let board = play(&app).session.board(false);
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    for (from, to, label, want) in [
        (Whose::Mine, Whose::Bots, "The bot's trash (2)", &board.opp.trash),
        (Whose::Bots, Whose::Mine, "Your trash (3)", &board.me.trash),
    ] {
        let open = looks(&mut app);
        assert_eq!(open.iter().map(|l| l.1).collect::<Vec<_>>(), vec![from]);
        let button = button_in(&mut app, open[0].0, label);
        let at = rect(&app, button).center();
        assert!(reaches(&mut app, at, button), "the mouse reaches {label:?}");
        click_at(&mut app, at);
        let open = looks(&mut app);
        assert_eq!(open.iter().map(|l| l.1).collect::<Vec<_>>(), vec![to], "{label:?} switches");
        let cards = look_cards(&mut app, open[0].0);
        assert_eq!(
            cards.iter().map(|c| c.1).collect::<Vec<_>>(),
            want.iter().map(|b| b.card).collect::<Vec<_>>(),
            "the cards of the other trash"
        );
    }
}

/// A right-button drag across the put-back row neither reorders the cards nor reads one; a right
/// click that doesn't drag still reads.
#[test]
fn a_right_drag_across_the_put_back_row_changes_nothing() {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    let dir = TempDir::new("right-drag");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).session = put_back_session(&app);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    let order = |app: &mut App| put_back_slots(app).iter().map(|c| c.1).collect::<Vec<_>>();
    let before = order(&mut app);
    let row = put_back_slots(&mut app);
    let (from, to) = (rect(&app, row[0].0).center(), rect(&app, row[2].0).center());
    assert!(reaches(&mut app, from, row[0].0));
    mouse(&mut app, from, PointerAction::Press(PointerButton::Secondary));
    for step in 1..=4 {
        let at = from.lerp(to, step as f32 / 4.0);
        mouse(&mut app, at, PointerAction::Move { delta: (to - from) / 4.0 });
    }
    assert_eq!(order(&mut app), before, "the cards don't move during the drag");
    mouse(&mut app, to, PointerAction::Release(PointerButton::Secondary));
    updates(&mut app, 3);
    assert_eq!(order(&mut app), before, "or after it");
    let view = play(&app).session.board(false).arrange.expect("still a put-back");
    assert_eq!(play(&app).put_back_order(&view), before, "the order to send is unchanged");
    assert_eq!(play(&app).reading, None, "a right drag reads nothing");
    assert!(entities::<With<optcg_app::CardReader>>(&mut app).is_empty());

    let row = put_back_slots(&mut app);
    let at = rect(&app, row[0].0).center();
    assert!(reaches(&mut app, at, row[0].0));
    right_click_at(&mut app, at);
    assert_eq!(
        play(&app).reading.map(|p| p.uid),
        Some(Some(row[0].1)),
        "a right click with no drag reads"
    );
}

/// A right click on End turn does nothing, and one on the window's None does nothing; a left click
/// on each plays its option.
#[test]
fn a_right_click_on_a_banner_button_does_nothing() {
    let dir = TempDir::new("right-buttons");
    let mut app = built(&dir.0, pickable, |s| s.hand(Seat::P0, &[FILLER; 2]));
    let end = one::<EndTurnButton>(&mut app);
    let at = rect(&app, end).center();
    assert!(reaches(&mut app, at, end), "the mouse is over End turn");
    let now = serial(&app);
    right_click_at(&mut app, at);
    assert_eq!(serial(&app), now, "a right click on End turn plays nothing");
    assert_eq!(play(&app).session.board(false).me.hand.len(), 2);
    click_at(&mut app, at);
    assert!(serial(&app) > now, "a left click ends the turn");

    // A button of the window: the search's None.
    let mut app = searching(&dir.0, 5, pickable);
    let button = one::<optcg_app::NoneButton>(&mut app);
    let at = rect(&app, button).center();
    assert!(reaches(&mut app, at, button), "the mouse is over it");
    let now = serial(&app);
    right_click_at(&mut app, at);
    assert_eq!(serial(&app), now, "a right click plays nothing");
    let at = rect(&app, button).center();
    click_at(&mut app, at);
    assert!(serial(&app) > now, "a left click plays the option");
}

/// Plays on until I decide a move with a card of mine that has moves and no step that picks
/// several is open, and returns that card.
fn to_a_card_with_moves(app: &mut App, rng: &mut Rng) -> Uid {
    for _ in 0..2_000 {
        if play(app).session.waiting() == Waiting::Me {
            let board = play(app).session.board(false);
            let mine = std::iter::once(&board.me.leader)
                .chain(&board.me.characters)
                .chain(&board.me.hand);
            let found = mine.filter(|b| b.actionable).find_map(|b| b.uid);
            if let Some(uid) = found.filter(|_| board.many.is_none()) {
                app.update();
                return uid;
            }
        }
        if play(app).session.waiting() == Waiting::Bot {
            send(app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(app, rng);
        }
    }
    panic!("no decision of mine had a card with moves");
}

/// Zach's game at ST25-001 Alvida's "draw 3 cards and trash 2 cards from your hand" (ruling R39).
fn alvida_trashes_two(app: &mut App) {
    let path = optcg_cards::repo_path("engine/playtests/1794844682-buggy_user-vs-rocks.json");
    let mut playtest = optcg_play::playtest::Playtest::load(&path).expect("Zach's game loads");
    playtest.saved.choices.truncate(64);
    playtest.log.clear();
    playtest.result = None;
    playtest.flags.clear();
    let db = app.world().resource::<optcg_app::Library>().db.clone();
    play_mut(app).session =
        optcg_play::session::Session::resume(db, playtest).expect("the cut game resumes");
    play_mut(app).dirty = true;
    updates(app, 3);
}

/// A right press, a move of 10 points inside the card and a release on it is a right drag that
/// ends on the card it began on, so Bevy sends a click there: it reads nothing.
#[test]
fn a_short_right_drag_that_ends_on_its_card_reads_nothing() {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    let dir = TempDir::new("right-drag-short");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).session = put_back_session(&app);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    let row = put_back_slots(&mut app);
    let from = rect(&app, row[0].0).center();
    let to = from + Vec2::new(10.0, 0.0);
    assert!(reaches(&mut app, from, row[0].0), "the mouse is over the card");
    mouse(&mut app, from, PointerAction::Press(PointerButton::Secondary));
    mouse(&mut app, to, PointerAction::Move { delta: to - from });
    assert!(reaches(&mut app, to, row[0].0), "the pointer is still over the card");
    mouse(&mut app, to, PointerAction::Release(PointerButton::Secondary));
    updates(&mut app, 3);
    assert_eq!(play(&app).reading, None, "a right drag reads nothing");
    assert!(entities::<With<optcg_app::CardReader>>(&mut app).is_empty());
}

// The pop-up window (ruling R59): over the table, below the buttons at the top of the margins,
// its cards large.

/// The window's box of the card `uid`.
fn box_of_window(app: &mut App, uid: Uid) -> Entity {
    let list = one::<PopUpCards>(app);
    cards_under(app, list)
        .into_iter()
        .find(|c| c.1 == Some(uid))
        .map(|c| c.0)
        .expect("the card is in the window")
}

/// The window's buttons, those of its row: not Hide, which is in its header.
fn window_buttons(app: &mut App) -> Vec<Entity> {
    let window = one::<PopUpWindow>(app);
    entities::<With<bevy::ui_widgets::Button>>(app)
        .into_iter()
        .filter(|&b| {
            under(app, b, window)
                && app.world().get::<CardNode>(b).is_none()
                && app.world().get::<HideButton>(b).is_none()
        })
        .collect()
}

/// At Mr. 3's search, in every window shape and with each combination of open panels, the window
/// lies inside the table, below the bottoms of the tools button, the turn chip and the Log button,
/// beside the open panels and not over them, and a click on the tools button or the Log button
/// still reaches it.
#[test]
fn the_window_covers_the_table_below_its_buttons() {
    for shape in [SMALLEST].into_iter().chain(OTHER_SHAPES) {
        let dir = TempDir::new("window-place");
        let mut app = searching_in(&dir.0, shape, 5, CROSS_GUILD_TOP, pickable);
        for (tools, log) in [(false, false), (true, false), (false, true), (true, true)] {
            if play(&app).tools_open != tools {
                send(&mut app, UiCommand::ToggleTools);
            }
            if play(&app).log_open != log {
                send(&mut app, UiCommand::ToggleLog);
            }
            updates(&mut app, 4);
            let at = format!("{:?} tools {tools} log {log}", shape.0);
            let (table, window) = (table_rect(&mut app), rect_of::<PopUpWindow>(&mut app));
            assert!(inside(table, window), "{at}: the window {window:?} leaves the table {table:?}");
            let inset = (WINDOW_INSET * shape.scale()).round();
            assert!(
                (window.min.x - table.min.x - inset).abs() <= 0.5
                    && (table.max.x - window.max.x - inset).abs() <= 0.5
                    && (table.max.y - window.max.y - inset).abs() <= 0.5,
                "{at}: {inset} inside the table's edges: {window:?} in {table:?}"
            );
            let lowest = [
                rect_of::<ToolsButton>(&mut app).max.y,
                rect_of::<TurnChip>(&mut app).max.y,
                rect_of::<LogButton>(&mut app).max.y,
            ]
            .into_iter()
            .fold(f32::MIN, f32::max);
            assert!(
                (window.min.y - lowest - inset).abs() <= 0.5,
                "{at}: the window at {} is {inset} under the lowest button, which ends at {lowest}",
                window.min.y
            );
            for panel in entities::<Or<(With<ToolsPanel>, With<SidePanel>)>>(&mut app) {
                assert!(!overlap(window, rect(&app, panel)), "{at}: the window covers a panel");
            }
            for button in [
                one::<ToolsButton>(&mut app),
                one::<LogButton>(&mut app),
            ] {
                let center = rect(&app, button).center();
                assert!(reaches(&mut app, center, button), "{at}: a button is out of reach");
            }
        }
    }
}

/// A failed save adds the "Not saved" chip, which can wrap the header onto a third row: the window
/// still starts `WINDOW_INSET` under the lowest of them, and the chip shows whole above it.
#[test]
fn the_window_clears_the_not_saved_chip() {
    let dir = TempDir::new("window-not-saved");
    let mut app = searching(&dir.0, 5, |_| {});
    open_panels(&mut app);
    app.world_mut().resource_mut::<optcg_app::SaveProblem>().0 = Some("disk full".to_owned());
    play_mut(&mut app).dirty = true;
    updates(&mut app, 4);
    let chip = one::<optcg_app::NotSavedChip>(&mut app);
    let window = rect_of::<PopUpWindow>(&mut app);
    let lowest = [
        rect(&app, chip).max.y,
        rect_of::<ToolsButton>(&mut app).max.y,
        rect_of::<TurnChip>(&mut app).max.y,
        rect_of::<LogButton>(&mut app).max.y,
    ]
    .into_iter()
    .fold(f32::MIN, f32::max);
    assert!(whole(&app, chip), "the chip shows whole");
    assert!(
        (window.min.y - lowest - WINDOW_INSET).abs() <= 0.5,
        "the window at {} is {WINDOW_INSET} under the chip row ending at {lowest}",
        window.min.y
    );
}

/// At 1280×800 with the tools menu and the Log open, the title, the buttons and the first row of
/// cards show whole in the window, and scrolling to the end shows the last card whole.
#[test]
fn the_window_fits_with_both_panels_open() {
    let dir = TempDir::new("window-fits");
    let mut app = searching(&dir.0, 5, |app| {
        app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    });
    open_panels(&mut app);
    let window = rect_of::<PopUpWindow>(&mut app);
    let title = one::<PopUpTitle>(&mut app);
    assert!(whole(&app, title) && inside(window, rect(&app, title)), "the title shows");
    let buttons = window_buttons(&mut app);
    assert!(buttons.len() >= 2, "confirm and None");
    for b in buttons {
        assert!(whole(&app, b) && inside(window, rect(&app, b)), "a button shows whole");
    }
    let list = one::<PopUpCards>(&mut app);
    // Five cards to a row: their widths and four gaps of 8 points fit in the list less its 4-point
    // edges.
    let inner = rect(&app, list).width() - 2.0 * 4.0;
    let five = 5.0 * POPUP_CARD.0 + 4.0 * 8.0;
    assert!(inner >= five - 0.5, "the list holds {inner} points of a row, five cards need {five}");
    let cards = cards_under(&mut app, list);
    assert_eq!(cards.len(), 4);
    let first_row = cards[0].3.center().y;
    for c in cards.iter().filter(|c| (c.3.center().y - first_row).abs() < 1.0) {
        assert!(whole(&app, c.0) && inside(window, c.3), "the first row shows whole");
    }
    wheel(&mut app, cards[0].0, Vec2::new(0.0, -10_000.0));
    updates(&mut app, 2);
    let cards = cards_under(&mut app, list);
    let last = cards.last().expect("cards");
    assert!(
        whole(&app, last.0) && inside(rect(&app, list), last.3),
        "scrolled to the end, the last card {:?} shows whole",
        last.3
    );
}

/// A trash pick over a trash of 25 cards scrolls: at each position every card that shows whole
/// lies inside the list, above the button row, and every card shows whole at some position.
#[test]
fn a_long_trash_pick_scrolls() {
    let dir = TempDir::new("window-long-trash");
    let mut app = layout_app(&dir.0);
    app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    let mut trash = vec![PURPLE_EVENT];
    trash.extend([FILLER; 24]);
    pink_trash_pick(&mut app, &trash);
    open_panels(&mut app);
    let list = one::<PopUpCards>(&mut app);
    assert!(!fits(&app, list), "25 cards need more room than there is");
    let mut q = app.world_mut().query::<&bevy::ui_widgets::Scrollbar>();
    assert!(q.iter(app.world()).any(|b| b.target == list), "a scrollbar beside the cards");
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..40 {
        let list_rect = rect_of::<PopUpCards>(&mut app);
        let buttons_top = window_buttons(&mut app)
            .into_iter()
            .map(|b| rect(&app, b).min.y)
            .fold(f32::MAX, f32::min);
        let cards = cards_under(&mut app, list);
        assert_eq!(cards.len(), 25);
        for c in &cards {
            if whole(&app, c.0) {
                // `whole` allows a point of rounding, and so does this.
                assert!(
                    c.3.min.y >= list_rect.min.y - 1.0
                        && c.3.max.y <= list_rect.max.y + 1.0
                        && c.3.max.y <= buttons_top + 0.5,
                    "a card {:?} shows whole outside its list {list_rect:?} or under the buttons",
                    c.3
                );
                seen.insert(c.1);
            }
        }
        wheel(&mut app, cards[0].0, Vec2::new(0.0, -40.0));
        app.update();
    }
    assert_eq!(seen.len(), 25, "every card showed whole at some position");

    // Scrolled to the end, a redraw (selecting the one card I can take) keeps the scroll.
    let last_whole = |app: &mut App| {
        let list = one::<PopUpCards>(app);
        let list_rect = rect(app, list);
        let cards = cards_under(app, list);
        let last = *cards.last().expect("cards");
        whole(app, last.0) && last.3.max.y <= list_rect.max.y + 1.0
    };
    assert!(last_whole(&mut app), "scrolled to the end, the last card shows");
    let offered = play(&app).session.board(false).popup.expect("a window").take.expect("a take").offered[0];
    let card = box_of_window(&mut app, offered);
    app.world_mut().trigger(bevy::ui_widgets::Activate { entity: card });
    updates(&mut app, 3);
    assert_eq!(play(&app).picked(), [offered], "the card is selected: the board was drawn again");
    assert!(last_whole(&mut app), "and the window kept its scroll");
}

/// The window's cards are `POPUP_CARD` large, grown by the row scale.
#[test]
fn window_cards_are_large() {
    for shape in [SMALLEST].into_iter().chain(OTHER_SHAPES) {
        let dir = TempDir::new("window-card-size");
        let mut app = searching_in(&dir.0, shape, 5, CROSS_GUILD_TOP, |_| {});
        let list = one::<PopUpCards>(&mut app);
        let want = Vec2::new(POPUP_CARD.0, POPUP_CARD.1) * shape.scale();
        let cards = cards_under(&mut app, list);
        assert_eq!(cards.len(), 4);
        for c in cards {
            assert!(near(c.3.size(), want), "{:?}: a card is {:?}, want {want:?}", shape.0, c.3.size());
        }
    }
}

/// A [Trigger] question: the Life card is `TRIGGER_CARD` large grown by the row scale and shows
/// whole, with its [Trigger] text beside it and the two buttons clear of both, all inside the
/// window, in every window shape with the panels closed and open.
#[test]
fn the_trigger_window_shows_the_card_large_with_its_text() {
    use optcg_app::{DontUseTrigger, TRIGGER_CARD, UseTrigger};
    for shape in [SMALLEST].into_iter().chain(OTHER_SHAPES) {
        for panels in [false, true] {
            let dir = TempDir::new("window-trigger");
            let mut app = layout_app_sized(&dir.0, shape.0);
            let setup = setup(&app, First::Me, 1);
            send(&mut app, UiCommand::Start(setup));
            updates(&mut app, 2);
            put_at_trigger(&mut app);
            if panels {
                open_panels(&mut app);
            }
            let at = format!("{:?} panels {panels}", shape.0);
            let window_entity = one::<PopUpWindow>(&mut app);
            let window = rect(&app, window_entity);
            let cards = cards_under(&mut app, window_entity);
            assert_eq!(cards.len(), 1, "{at}: the Life card alone");
            let card = cards[0].3;
            let want = Vec2::new(TRIGGER_CARD.0, TRIGGER_CARD.1) * shape.scale();
            assert!(near(card.size(), want), "{at}: the card is {:?}, want {want:?}", card.size());
            assert!(
                whole(&app, cards[0].0) && inside(window, card),
                "{at}: the card {card:?} shows whole in {window:?}"
            );
            let words = play(&app).session.detail(cards[0].2).trigger;
            let mut q = app.world_mut().query::<(Entity, &Text)>();
            let found: Vec<Entity> = q
                .iter(app.world())
                .filter(|(_, t)| t.0 == words)
                .map(|(e, _)| e)
                .collect();
            assert_eq!(found.len(), 1, "{at}: the [Trigger] text {words:?} is drawn once");
            let text = rect(&app, found[0]);
            assert!(
                whole(&app, found[0]) && inside(window, text),
                "{at}: the text {text:?} shows whole in {window:?}"
            );
            assert!(
                text.min.x >= card.max.x - 0.5 && !overlap(text, card),
                "{at}: the text {text:?} is beside the card {card:?}"
            );
            let buttons = window_buttons(&mut app);
            assert_eq!(buttons.len(), 2, "{at}: Use and Don't use");
            for b in [one::<UseTrigger>(&mut app), one::<DontUseTrigger>(&mut app)] {
                let r = rect(&app, b);
                assert!(buttons.contains(&b), "{at}: a button of the window");
                assert!(
                    whole(&app, b) && inside(window, r) && !overlap(r, card) && !overlap(r, text),
                    "{at}: a button {r:?} shows whole, clear of the card and its text"
                );
            }
        }
    }
}

/// Hide (ruling R62), at Mr. 3's search in every window shape, with each combination of open
/// panels and two sizes of hand: the bar lies inside the right margin at End turn's place, its
/// bottom at the table's bottom, over no card of either mat or either hand, its words show whole,
/// and a real click reaches it.
#[test]
fn the_bar_sits_at_the_foot_of_the_table() {
    let mut checked = 0;
    for shape in [SMALLEST].into_iter().chain(OTHER_SHAPES) {
        for hand in [5, 9] {
            let dir = TempDir::new("bar-place");
            let mut app = searching_in(&dir.0, shape, hand, CROSS_GUILD_TOP, pickable);
            let button = one::<HideButton>(&mut app);
            activate(&mut app, button);
            for (tools, log) in [(false, false), (true, false), (false, true), (true, true)] {
                if play(&app).tools_open != tools {
                    send(&mut app, UiCommand::ToggleTools);
                }
                if play(&app).log_open != log {
                    send(&mut app, UiCommand::ToggleLog);
                }
                updates(&mut app, 4);
                let at = format!("{:?} hand {hand} tools {tools} log {log}", shape.0);
                assert!(entities::<With<PopUpWindow>>(&mut app).is_empty(), "{at}: no window");
                let (table, bar) = (table_rect(&mut app), rect_of::<PopUpBar>(&mut app));
                let margin = rect_of::<RightMargin>(&mut app);
                assert!(inside(margin, bar), "{at}: the bar {bar:?} leaves the right margin {margin:?}");
                assert!(
                    (table.max.y - bar.max.y).abs() <= 8.0,
                    "{at}: the bar {bar:?} is at the foot of the table {table:?}"
                );
                assert!(bar.height() <= 100.0 * shape.scale(), "{at}: the bar {bar:?} is a small button");
                for card in entities::<With<CardNode>>(&mut app) {
                    assert!(
                        !overlap(bar, rect(&app, card)),
                        "{at}: the bar {bar:?} covers a card at {:?}",
                        rect(&app, card)
                    );
                }
                let bar_entity = one::<PopUpBar>(&mut app);
                let mut words = 0;
                for text in entities::<With<Text>>(&mut app) {
                    if under(&app, text, bar_entity) {
                        words += 1;
                        let r = rect(&app, text);
                        assert!(
                            whole(&app, text) && inside(bar, r),
                            "{at}: the bar's words {r:?} show whole in {bar:?}"
                        );
                        assert!(r.width() >= 30.0, "{at}: the words {r:?} have room to read");
                    }
                }
                assert_eq!(words, 2, "{at}: \"Show the window\" and the title");
                assert!(reaches(&mut app, bar.center(), bar_entity), "{at}: the bar is out of reach");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 32);
}

/// The scroll of the window's list.
fn list_scroll(app: &mut App) -> f32 {
    let list = one::<PopUpCards>(app);
    app.world().get::<ScrollPosition>(list).expect("a scroll").y
}

/// Hide keeps the window's scroll (ruling R62): after Hide and Show, and after a look at a trash
/// opened and closed from under the bar, the list is where it was.
#[test]
fn hide_keeps_the_windows_scroll() {
    let dir = TempDir::new("hide-scroll");
    let mut app = layout_app(&dir.0);
    app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    let mut trash = vec![PURPLE_EVENT];
    trash.extend([FILLER; 24]);
    pink_trash_pick(&mut app, &trash);
    let list = one::<PopUpCards>(&mut app);
    let first = cards_under(&mut app, list)[0].0;
    for _ in 0..2 {
        wheel(&mut app, first, Vec2::new(0.0, -40.0));
    }
    updates(&mut app, 2);
    let at = list_scroll(&mut app);
    assert!(at > 10.0, "the list is scrolled: {at}");

    send(&mut app, UiCommand::HidePopUp);
    updates(&mut app, 3);
    send(&mut app, UiCommand::ShowPopUp);
    updates(&mut app, 3);
    assert!((list_scroll(&mut app) - at).abs() <= 0.5, "Hide and Show keep the scroll");

    send(&mut app, UiCommand::HidePopUp);
    updates(&mut app, 3);
    send(&mut app, UiCommand::ShowTrash(Some(Whose::Mine)));
    updates(&mut app, 3);
    send(&mut app, UiCommand::ShowTrash(None));
    updates(&mut app, 3);
    send(&mut app, UiCommand::ShowPopUp);
    updates(&mut app, 3);
    assert!(
        (list_scroll(&mut app) - at).abs() <= 0.5,
        "a look opened from under the bar leaves the scroll as it was: {} not {at}",
        list_scroll(&mut app)
    );
}

/// Presses Hide with the mouse: the button shows whole inside the window and is reached at its
/// middle, and the click leaves the bar and no window.
fn click_hide(app: &mut App, at: &str) {
    let window = rect_of::<PopUpWindow>(app);
    let button = one::<HideButton>(app);
    let r = rect(app, button);
    assert!(whole(app, button) && inside(window, r), "{at}: Hide {r:?} shows whole in {window:?}");
    assert!(reaches(app, r.center(), button), "{at}: Hide is out of reach");
    click_at(app, r.center());
    updates(app, 3);
    assert!(play(app).popup_is_hidden(), "{at}: the click hid the window");
    assert_eq!(entities::<With<PopUpBar>>(app).len(), 1, "{at}: the bar shows");
    assert!(entities::<With<PopUpWindow>>(app).is_empty(), "{at}: no window");
}

/// Hide is a button of the window that the mouse reaches, at every shape for a search, and for a
/// trash pick and a [Trigger] with both panels open at 1280×800. Once it is pressed, the cards of
/// my hand, which the window covered, are reached.
#[test]
fn the_hide_button_is_pressed_with_the_mouse() {
    for shape in [SMALLEST].into_iter().chain(OTHER_SHAPES) {
        let dir = TempDir::new("hide-click");
        let mut app = searching_in(&dir.0, shape, 5, CROSS_GUILD_TOP, pickable);
        // The board is drawn again after each click, so the card is found again each time.
        let hand_card = |app: &mut App| {
            let hand = one::<MyHand>(app);
            // The last card of a fanned hand shows whole.
            let cards: Vec<Entity> = entities::<With<CardNode>>(app)
                .into_iter()
                .filter(|&c| under(app, c, hand))
                .collect();
            let card = cards
                .into_iter()
                .max_by(|&a, &b| rect(app, a).center().x.total_cmp(&rect(app, b).center().x))
                .expect("a card of my hand");
            (card, rect(app, card).center())
        };
        let (card, middle) = hand_card(&mut app);
        assert!(!reaches(&mut app, middle, card), "{:?}: the window covers my hand", shape.0);
        click_hide(&mut app, &format!("{:?} search", shape.0));
        let (card, middle) = hand_card(&mut app);
        assert!(reaches(&mut app, middle, card), "{:?}: my hand is reached under the bar", shape.0);
    }

    let dir = TempDir::new("hide-click-trash");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let game = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(game));
    updates(&mut app, 2);
    pink_trash_pick(&mut app, &[PURPLE_EVENT, FILLER, GREEN_EVENT]);
    open_panels(&mut app);
    click_hide(&mut app, "trash pick");

    let dir = TempDir::new("hide-click-trigger");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let game = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(game));
    updates(&mut app, 2);
    put_at_trigger(&mut app);
    open_panels(&mut app);
    click_hide(&mut app, "trigger");
}

/// Every node of the replay bar lies inside the right margin and the bar, over no card of the
/// bot's hand or of the window, the bar is as tall as its content needs, and the pointer reaches
/// each button and the slider.
fn check_bar(app: &mut App, what: &str) {
    let bar = one::<ReplayBar>(app);
    let (margin, bar_rect) = (rect_of::<RightMargin>(app), rect(app, bar));
    assert!(inside(margin, bar_rect), "{what}: the bar {bar_rect:?} is in the margin {margin:?}");
    assert!(inside(WINDOW, bar_rect), "{what}");
    let nodes: Vec<Entity> = entities::<With<ComputedNode>>(app)
        .into_iter()
        .filter(|&e| under(app, e, bar))
        .collect();
    assert!(nodes.len() > 10, "{what}: the bar's nodes: {}", nodes.len());
    for &node in &nodes {
        let r = rect(app, node);
        assert!(inside(margin, r), "{what}: {r:?} is in the margin {margin:?}");
        assert!(inside(bar_rect, r), "{what}: {r:?} is in the bar {bar_rect:?}");
    }
    let hand = entities::<Or<(With<CardBack>, With<KnownCard>)>>(app);
    assert!(!hand.is_empty(), "{what}: the bot holds cards");
    for card in hand {
        assert!(!overlap(rect(app, card), bar_rect), "{what}: a hand card is under the bar");
    }
    // The window's cards, which the window spreads over the margin too, stay clear of the bar.
    for card in entities::<With<CardNode>>(app) {
        let lists = entities::<With<PopUpCards>>(app);
        if lists.iter().any(|&l| under(app, card, l)) {
            assert!(!overlap(rect(app, card), bar_rect), "{what}: a window card is under the bar");
        }
    }
    let mut targets = entities::<With<TransportButton>>(app);
    assert_eq!(targets.len(), 5, "{what}");
    targets.push(one::<ReplaySlider>(app));
    targets.push(one::<CloseReplayButton>(app));
    targets.extend(entities::<With<PlayFromHereButton>>(app));
    for target in targets {
        let at = rect(app, target).center();
        assert!(reaches(app, at, target), "{what}: the pointer at {at:?} reaches {target:?}");
    }
}

/// Ruling R66, at 1280×800 with the tools menu and the Log open, at Zach's search: the bar fits
/// and stays reachable paused and playing, and a hidden window's bar lies above it. A short
/// replay's note and a flag notice together still fit.
#[test]
fn the_replay_bar_fits_and_stays_reachable() {
    let dir = TempDir::new("replay-bar-layout");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let mut app = replay_in(app, |_| {});
    open_panels(&mut app);
    to_my_search(&mut app);
    updates(&mut app, 5);
    check_bar(&mut app, "paused");
    let paused = rect_of::<ReplayBar>(&mut app);
    // Playing: the wider Pause label.
    send(&mut app, UiCommand::TogglePlaying);
    updates(&mut app, 3);
    play_mut(&mut app).replay.as_mut().expect("a replay").speed = BotSpeed::Slow;
    check_bar(&mut app, "playing");
    send(&mut app, UiCommand::TogglePlaying);
    updates(&mut app, 3);
    // The window's bar, after Hide, lies wholly above the replay bar.
    send(&mut app, UiCommand::HidePopUp);
    updates(&mut app, 5);
    let hide = rect_of::<PopUpBar>(&mut app);
    let bar = one::<ReplayBar>(&mut app);
    let bar_rect = rect(&app, bar);
    assert!(hide.max.y <= bar_rect.min.y + 0.5, "{hide:?} is above {bar_rect:?}");
    assert!(inside(rect_of::<RightMargin>(&mut app), hide));
    // The tallest bar, with the flag notice, still fits and leaves the bot's hand alone.
    play_mut(&mut app).replay.as_mut().expect("a replay").notice =
        Some("Flag saved in a new game file: 2026-12-06_12-00-00_buggy_user_rocks.json".to_owned());
    updates(&mut app, 5);
    check_bar(&mut app, "with a notice");
    let tall = rect_of::<ReplayBar>(&mut app);
    assert!(tall.height() > paused.height(), "the notice made the bar taller");
    let hide = rect_of::<PopUpBar>(&mut app);
    assert!(hide.max.y <= tall.min.y + 0.5, "{hide:?} is above {tall:?}");
    // The same, with the window drawn, not hidden: its cards clear the tall bar.
    send(&mut app, UiCommand::ShowPopUp);
    updates(&mut app, 5);
    assert_eq!(entities::<With<PopUpWindow>>(&mut app).len(), 1, "the window is drawn");
    check_bar(&mut app, "with a notice, the window shown");
    // A short replay: its note wraps in the bar with the notice.
    open_short_copy(&mut app);
    send(&mut app, UiCommand::ReplayTo(40));
    updates(&mut app, 5);
    play_mut(&mut app).replay.as_mut().expect("a replay").notice =
        Some("Flag saved in a new game file: 2026-12-06_12-00-00_buggy_user_rocks.json".to_owned());
    updates(&mut app, 5);
    assert_eq!(entities::<With<OlderRulesNote>>(&mut app).len(), 1);
    check_bar(&mut app, "short, with a notice");
}

/// Ruling R65 (fallback): in a replay the window stops at the right margin's left edge, so a
/// window of many cards, the trash look of a late game, leaves none under the replay bar, at
/// the paused row and with the note and a flag notice.
#[test]
fn a_big_trash_look_in_a_replay_clears_the_bar() {
    let dir = TempDir::new("replay-big-trash");
    let mut app = layout_app(&dir.0);
    pickable(&mut app);
    let mut app = replay_in(app, |_| {});
    open_panels(&mut app);
    // The replay's board is swapped for a position whose trash holds 32 cards.
    put_in_position(&mut app, |s| s.hand(Seat::P1, &[FILLER; 5]).trash(Seat::P0, &[FILLER; 32]));
    assert!(play(&app).replaying());
    send(&mut app, UiCommand::ShowTrash(Some(Whose::Mine)));
    updates(&mut app, 5);
    let window = rect_of::<PopUpWindow>(&mut app);
    let margin = rect_of::<RightMargin>(&mut app);
    assert!(window.max.x <= margin.min.x + 0.5, "{window:?} stops at the margin {margin:?}");
    let cards = |app: &mut App| {
        let lists = entities::<With<PopUpCards>>(app);
        entities::<With<CardNode>>(app)
            .into_iter()
            .filter(|&c| lists.iter().any(|&l| under(app, c, l)))
            .count()
    };
    assert!(cards(&mut app) >= 32, "the look draws its cards: {}", cards(&mut app));
    check_bar(&mut app, "a big trash look");
    play_mut(&mut app).replay.as_mut().expect("a replay").notice =
        Some("Flag saved in a new game file: 2026-12-06_12-00-00_buggy_user_rocks.json".to_owned());
    updates(&mut app, 5);
    assert_eq!(entities::<With<PopUpWindow>>(&mut app).len(), 1, "the look is drawn");
    check_bar(&mut app, "a big trash look with a notice");
}

/// A board at 1280×800 in `activate_position`, with `more` added to the app first.
fn activate_board(dir: &std::path::Path, more: impl FnOnce(&mut App)) -> App {
    let mut app = layout_app(dir);
    more(&mut app);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    activate_position(&mut app);
    app
}

/// The Activate button in the spot that is filled, if it has one.
fn spots_activate(app: &mut App) -> Option<Entity> {
    let spot = one::<MoveSpot>(app);
    let found: Vec<Entity> = entities::<With<OptionButton>>(app)
        .into_iter()
        .filter(|&e| under(app, e, spot))
        .collect();
    found.into_iter().find(|&e| texts_under(app, e) == ["Activate"])
}

/// The mat card `uid`'s node.
fn mat_card(app: &mut App, uid: Uid) -> Entity {
    my_card_box(app, uid)
}

/// Ruling R72: no card carries a button, and a card's tags sit at its top, where the Activate
/// button used to push them down.
#[test]
fn no_card_carries_a_button_and_its_tags_sit_at_its_top() {
    let dir = TempDir::new("layout-activate-top");
    let mut app = activate_board(&dir.0, |_| {});
    let board = play(&app).session.board(false);
    let luffy = app.world().resource::<optcg_app::Library>().db.idx(ACT_CHARACTER).expect("Luffy");
    let in_hand = board.me.hand.iter().find(|b| b.card == luffy).and_then(|b| b.uid).expect("Luffy in my hand");
    let options = play(&app).session.options();
    let play_him = options
        .iter()
        .find(|o| o.card == Some(in_hand) && o.label.starts_with("Play"))
        .unwrap_or_else(|| panic!("Luffy can be played: {options:?}"));
    let now = serial(&app);
    send(&mut app, UiCommand::Choose { serial: now, index: play_him.index });
    updates(&mut app, 3);
    for card in entities::<With<CardNode>>(&mut app) {
        let buttons = entities::<With<OptionButton>>(&mut app);
        assert!(
            buttons.iter().all(|&b| !under(&app, b, card)),
            "an option button is on a card"
        );
    }
    let card = mat_card(&mut app, in_hand);
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let said: Vec<Entity> = q
        .iter(app.world())
        .filter(|(_, t)| t.0 == "just played")
        .map(|(e, _)| e)
        .collect();
    let tag = said
        .into_iter()
        .find(|&e| under(&app, e, card))
        .expect("the just played tag under his card");
    let (tag, face) = (rect(&app, tag), rect(&app, card));
    assert!(tag.min.y <= face.min.y + 4.0, "the tag {tag:?} lies at the top of {face:?}");
}

/// Ruling R72: with the tools menu and the Log open the cards are small, and the spot's Activate
/// is still reached by the mouse, for each card that has one.
#[test]
fn the_spots_activate_is_reached_with_both_panels_open() {
    let dir = TempDir::new("layout-activate-open");
    let mut app = activate_board(&dir.0, pickable);
    open_panels(&mut app);
    let board = play(&app).session.board(false);
    let mut reached = 0;
    for b in std::iter::once(&board.me.leader).chain(&board.me.characters).chain(&board.me.stage) {
        let uid = b.uid.expect("a uid");
        let card = my_card_box(&mut app, uid);
        let at = point_on(&mut app, card);
        click_at(&mut app, at);
        updates(&mut app, 2);
        assert_eq!(play(&app).selected, Some(uid));
        if let Some(button) = spots_activate(&mut app) {
            let centre = rect(&app, button).center();
            assert!(reaches(&mut app, centre, button), "{}'s Activate is reached at {centre:?}", b.name);
            reached += 1;
        }
        send(&mut app, UiCommand::Deselect);
        updates(&mut app, 2);
    }
    assert_eq!(reached, 4, "the Leader, both Luffys and Loguetown");
}

/// Ruling R72: the mouse on the spot's Activate points at its card (the cyan outline stays); a
/// click on it plays the option and empties the spot; the card's face selects it.
#[test]
fn a_click_on_the_spots_activate_plays_it_and_empties_the_spot() {
    use optcg_app::style::POINTED;
    let dir = TempDir::new("layout-activate-click");
    let mut app = activate_board(&dir.0, pickable);
    let board = play(&app).session.board(false);
    let luffy = app.world().resource::<optcg_app::Library>().db.idx(ACT_CHARACTER).expect("a card");
    let active = board
        .me
        .characters
        .iter()
        .find(|b| b.card == luffy && !b.rested)
        .and_then(|b| b.uid)
        .expect("the active Luffy");
    let loguetown = board.me.stage.iter().find_map(|b| b.uid).expect("Loguetown");

    let at = point_on_card(&mut app, active);
    click_at(&mut app, at);
    assert_eq!(play(&app).selected, Some(active), "a click on the card selects it");
    let button = spots_activate(&mut app).expect("the spot holds Activate");
    let centre = rect(&app, button).center();
    assert!(reaches(&mut app, centre, button));
    updates(&mut app, 2);
    let card = mat_card(&mut app, active);
    assert_eq!(
        app.world().get::<Outline>(card).expect("an outline").color,
        POINTED,
        "the mouse on the button points at its card"
    );
    let now = serial(&app);
    click_at(&mut app, centre);
    assert_eq!(serial(&app), now + 1, "the click played the option");
    assert_eq!(play(&app).selected, None, "and emptied the spot");
    assert!(entities::<With<MoveSpot>>(&mut app).is_empty(), "no spot is filled");

    // The Stage's own face selects it.
    let face = mat_box(&mut app, loguetown);
    let at = Vec2::new(face.center().x, face.max.y - 10.0);
    let card = mat_card(&mut app, loguetown);
    assert!(reaches(&mut app, at, card), "the mouse is over the Stage's face");
    click_at(&mut app, at);
    assert_eq!(play(&app).selected, Some(loguetown), "a click on the card selects it");
    assert_eq!(spots_of(&mut app), vec![loguetown]);
}

/// Ruling R72: a rested card is turned and its spot isn't: the spot's buttons are upright text,
/// wider than tall, reached by the mouse, and no node between them and the margin is turned.
#[test]
fn the_spot_stays_upright_for_a_rested_card() {
    let dir = TempDir::new("layout-activate-rested");
    let mut app = activate_board(&dir.0, pickable);
    let board = play(&app).session.board(false);
    let luffy = app.world().resource::<optcg_app::Library>().db.idx(ACT_CHARACTER).expect("Luffy");
    let rested = board
        .me
        .characters
        .iter()
        .find(|b| b.card == luffy && b.rested)
        .and_then(|b| b.uid)
        .expect("the rested Luffy");
    let card = mat_card(&mut app, rested);
    assert!(
        app.world().get::<UiTransform>(card).is_some_and(|t| t.rotation != Rot2::IDENTITY),
        "the card lies sideways"
    );
    let at = point_on(&mut app, card);
    click_at(&mut app, at);
    assert_eq!(play(&app).selected, Some(rested));
    let button = spots_activate(&mut app).expect("the rested Luffy can be activated");
    let margin = one::<RightMargin>(&mut app);
    let mut at = button;
    while at != margin {
        let turn = app.world().get::<UiTransform>(at).map(|t| t.rotation);
        assert!(
            turn.is_none_or(|r| r == Rot2::IDENTITY),
            "{at:?} between the button and the margin is turned"
        );
        at = app.world().get::<ChildOf>(at).expect("the button is under the margin").parent();
    }
    let b = rect(&app, button);
    assert!(b.width() > b.height(), "the button {b:?} is wider than tall");
    assert!(reaches(&mut app, b.center(), button), "the mouse reaches the button");
}

/// The labels in the left margin, "You · Blackbeard" and "Bot · Buggy" with "(picked at random)"
/// under it, stay inside the margin's 180 points with both panels open: a long name is cut with
/// "…", and the note is no wider than the margin either.
#[test]
fn the_player_labels_fit_the_margin_with_both_panels_open() {
    let dir = TempDir::new("labels-fit");
    let mut app = built(&dir.0, |_| {}, |s| s.hand(Seat::P0, &[FILLER; 2]));
    open_panels(&mut app);
    let long = "A deck whose name goes on and on and on past the margin";
    for (names, random) in [(["Blackbeard", "Buggy"], false), ([long, long], true), (["Blackbeard", "Buggy"], true)] {
        {
            let mut play = play_mut(&mut app);
            play.setup.mine.name = names[0].to_owned();
            play.setup.bots.name = names[1].to_owned();
            play.at_random = AtRandom { mine: random, bots: random };
            play.dirty = true;
        }
        updates(&mut app, 8);
        let margin = rect_of::<LeftMargin>(&mut app);
        assert!((margin.width() - 180.0).abs() < 1.0, "the margin is 180 wide with both panels open: {margin:?}");
        for whose in [Whose::Mine, Whose::Bots] {
            let mut q = app.world_mut().query::<(Entity, &PlayerLabel)>();
            let label = q.iter(app.world()).find(|(_, l)| l.0 == whose).map(|(e, _)| e).expect("a label");
            let mut texts = Vec::new();
            let mut stack = vec![label];
            while let Some(e) = stack.pop() {
                if let Some(text) = app.world().get::<Text>(e) {
                    texts.push((text.0.clone(), rect(&app, e)));
                }
                if let Some(children) = app.world().get::<Children>(e) {
                    stack.extend(children.iter().rev());
                }
            }
            let name = if whose == Whose::Mine { names[0] } else { names[1] };
            let who = if whose == Whose::Mine { "You" } else { "Bot" };
            assert_eq!(texts.len(), if random { 2 } else { 1 }, "{texts:?}");
            for (words, at) in &texts {
                assert!(
                    at.min.x >= margin.min.x - 0.5 && at.max.x <= margin.max.x + 0.5,
                    "{words:?} {at:?} stays in the margin {margin:?}"
                );
            }
            let first = &texts[0].0;
            if name == long {
                assert!(first.ends_with('\u{2026}') && first.starts_with(&format!("{who} · A deck")), "{first}");
            } else {
                assert_eq!(first, &format!("{who} · {name}"));
            }
            if random {
                assert_eq!(texts[1].0, "(picked at random)");
            }
        }
    }
}
