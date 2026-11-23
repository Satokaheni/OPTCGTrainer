//! The board laid out by Bevy's own UI layout, without a window, mostly at 1280×800: card sizes,
//! the three columns (ruling R47), the bot's hand, the prompt with my choices and my hand in the
//! left column (rulings R48, R49 and R52), the mats with a DON!! row of their own (rulings R50 and
//! R51) and the trash viewer over them (ruling R53), in windows from 1280×800 to 1280×1024 and
//! wide.

mod common;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    AttachedDon, AttackArrow, BotHand, BotSpeed, CardBack, CardMenu, CardNode, CardSection,
    CenterPrompt, ChoiceList, CostDon, DeckPile, DonDeckPile, KnownCard, LeftColumn, LifeCard, Mat,
    MyHand, OptionButton, PromptLines, PutBackButton, PutBackCard, StatusBadge, StepText,
    TrashList, TrashPile, TrashViewer, TuckedDon, UiCommand, Whose, Zone, ZoneName,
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
/// The card resolving, either seat's, is at least `SHOWN` size since Task 10: 60×83 (rulings R34
/// and R52).
const SHOWN_HEIGHT: f32 = 83.0;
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
/// The games the layout checks walk: each deck on each side.
const GAMES: [(&str, &str, u64); 2] = [("rocks", "buggy_user", 1), ("buggy_user", "rocks", 2)];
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

fn under(app: &App, entity: Entity, root: Entity) -> bool {
    let mut at = entity;
    while let Some(parent) = app.world().get::<ChildOf>(at) {
        at = parent.parent();
        if at == root {
            return true;
        }
    }
    false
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

#[test]
fn cards_are_bigger_than_before() {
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
            // Show everything and the trash viewer fit too.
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
    assert!(checked >= 200, "{checked} positions checked");
    // The tall prompts came up: cards to look at, a put-back row, an effect step.
    assert!(
        trays > 0 && put_backs > 0 && steps > 0 && lists > 10,
        "trays {trays}, put-backs {put_backs}, steps {steps}, lists {lists}"
    );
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

/// The one entity with `C`.
fn one<C: Component>(app: &mut App) -> Entity {
    let all = entities::<With<C>>(app);
    assert_eq!(all.len(), 1, "exactly one {}", std::any::type_name::<C>());
    all[0]
}

/// The rectangle of the one entity with `C`.
fn rect_of<C: Component>(app: &mut App) -> Rect {
    let e = one::<C>(app);
    rect(app, e)
}

/// One position in a window of `shape`: every card on the mats, in my hand and among the prompt's
/// cards is at least 25% taller than before, every box of a mat lies inside its zone, the zones
/// and the left column's three parts lie inside the window and clear of each other, and the
/// prompt lies in the left column between the bot's hand and mine.
fn check_in(app: &mut App, shape: Shape) {
    let at = format!("{:?} move {}", shape.0, serial(app));
    let window = shape.rect();
    let zones = entities::<With<Zone>>(app);
    let hand = one::<MyHand>(app);
    let lists = entities::<With<ChoiceList>>(app);
    for card in entities::<With<CardNode>>(app) {
        let table = zones.iter().any(|&z| under(app, card, z))
            || under(app, card, hand)
            || lists.iter().any(|&l| under(app, card, l));
        if !table || app.world().get::<LifeCard>(card).is_some() {
            continue;
        }
        let floor = BEFORE_FULL * 1.25;
        let h = rect(app, card).height();
        assert!(h >= floor, "{at}: a card {h} tall, want {floor}");
    }
    for &zone in &zones {
        let name = app.world().get::<Zone>(zone).expect("zone").name;
        let whose = app.world().get::<Zone>(zone).expect("zone").whose;
        let z = rect(app, zone);
        // Layout rounds each box to whole points, so at a scale such as 1.125 a box can end a
        // point past its zone.
        for r in zone_boxes(app, whose, name).into_iter().skip(1) {
            assert!(
                inside(z.inflate(0.5), r),
                "{at}: a box {r:?} leaves {whose:?}'s {name:?} {z:?}"
            );
        }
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
    let mut parts: Vec<(String, Rect)> = zones
        .iter()
        .map(|&z| {
            (
                format!("{:?}", app.world().get::<Zone>(z).expect("zone")),
                rect(app, z),
            )
        })
        .collect();
    let prompt_entity = one::<CenterPrompt>(app);
    let (bots_hand, prompt, mine) = (
        rect_of::<BotHand>(app),
        rect(app, prompt_entity),
        rect(app, hand),
    );
    parts.push(("the bot's hand".to_owned(), bots_hand));
    parts.push(("the prompt".to_owned(), prompt));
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
    // The prompt lies in the left column between the hands, and cuts what it holds at its sides.
    let clips = app
        .world()
        .get::<Node>(prompt_entity)
        .expect("a node")
        .overflow
        .x;
    assert_eq!(
        clips,
        OverflowAxis::Clip,
        "{at}: the prompt cuts what reaches past it"
    );
    let column = rect_of::<LeftColumn>(app);
    if !inside(column, prompt)
        || prompt.min.y < bots_hand.max.y - 0.5
        || prompt.max.y > mine.min.y + 0.5
    {
        let content = texts_under(app, prompt_entity);
        panic!(
            "{at}: the prompt {prompt:?} leaves the left column {column:?} between the hands, \
             {} to {}; it holds {content:?}",
            bots_hand.max.y, mine.min.y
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

/// The prompt's cards (ruling R52), in reading order.
fn choice_cards(app: &mut App) -> Vec<RowCard> {
    match entities::<With<ChoiceList>>(app)[..] {
        [list] => cards_under(app, list),
        [] => Vec::new(),
        _ => panic!("one list of cards in the prompt"),
    }
}

/// What the prompt's list holds (rulings R31, R34 and R52): the card resolving, either seat's,
/// until the game is over; then while I decide the cards the effect shows me or my put-back in
/// the order shown. Nothing of the bot's effect but its card.
fn wanted_choices(app: &App) -> Vec<(Option<Uid>, CardIdx)> {
    let board = play(app).session.board(false);
    let over = matches!(play(app).session.waiting(), Waiting::Over(_));
    let mut want: Vec<(Option<Uid>, CardIdx)> = board
        .resolving
        .iter()
        .filter(|_| !over)
        .map(|b| (b.uid, b.card))
        .collect();
    if board.my_decision {
        want.extend(
            board
                .tray
                .iter()
                .flat_map(|t| &t.cards)
                .map(|b| (b.uid, b.card)),
        );
        if let Some(view) = &board.arrange {
            for uid in play(app).put_back_order(view) {
                let b = view
                    .cards
                    .iter()
                    .find(|b| b.uid == Some(uid))
                    .expect("a put-back card");
                want.push((b.uid, b.card));
            }
        }
    }
    want
}

/// What a check of the left column met.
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

/// The left column at one position in a window of `shape` (rulings R47, R49 and R52). It lies left
/// of both mats with the bot's hand, the prompt and my hand top to bottom. My hand holds my hand's
/// cards in order, row by row, in one row or two, at hand size: each shows at least 24 points of
/// its width while I hold ten or fewer (10 with more), and the last of a row shows whole. The
/// prompt's list holds `wanted_choices` at hand size, and what shows of each lies in the left
/// column, clear of the mats' cards and my hand. Every button of the column shows whole inside it,
/// End turn on one line.
fn check_left(app: &mut App, shape: Shape, met: &mut Met) {
    let at = format!("{:?} move {}", shape.0, serial(app));
    let scale = shape.scale();
    let hand_size = HAND * scale;
    let board = play(app).session.board(false);
    let column_entity = one::<LeftColumn>(app);
    let column = rect(app, column_entity);
    assert!(
        inside(shape.rect(), column),
        "{at}: the left column {column:?} leaves the window"
    );
    for whose in [Whose::Bots, Whose::Mine] {
        let m = mat(app, whose);
        assert!(
            column.max.x <= m.min.x + 0.5,
            "{at}: the left column {column:?} reaches {whose:?}'s mat {m:?}"
        );
    }
    let parts = [
        ("the bot's hand", rect_of::<BotHand>(app)),
        ("the prompt", rect_of::<CenterPrompt>(app)),
        ("my hand", rect_of::<MyHand>(app)),
    ];
    for (name, r) in parts {
        assert!(
            inside(column, r),
            "{at}: {name} {r:?} leaves the left column {column:?}"
        );
    }
    for pair in parts.windows(2) {
        assert!(
            pair[0].1.max.y <= pair[1].1.min.y + 0.5,
            "{at}: {} {:?} is over {} {:?}",
            pair[0].0,
            pair[0].1,
            pair[1].0,
            pair[1].1
        );
    }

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
    let mut hand_cards = Vec::new();
    for row in &rows {
        let boxes: Vec<Entity> = row.iter().map(|c| c.0).collect();
        for (c, strip) in row.iter().zip(strips(app, &boxes, false)) {
            assert!(
                near(c.3.size(), hand_size),
                "{at}: a hand card is {:?}, want {hand_size:?}",
                c.3.size()
            );
            assert!(
                inside(column, c.3),
                "{at}: a hand card {:?} leaves the left column {column:?}",
                c.3
            );
            assert!(
                strip >= least - 0.5,
                "{at}: a hand card shows {strip} points of {n}"
            );
            met.fanned += usize::from(strip < hand_size.x - 0.5);
            hand_cards.push(c.3);
        }
        let last = row.last().expect("a card");
        assert!(whole(app, last.0), "{at}: a row's last card shows whole");
    }

    let zones = entities::<With<Zone>>(app);
    let mut mat_cards = Vec::new();
    for card in entities::<Or<(With<CardNode>, With<TuckedDon>)>>(app) {
        if zones.iter().any(|&z| under(app, card, z)) {
            mat_cards.push(rect(app, card));
        }
    }
    let choices = choice_cards(app);
    assert_eq!(
        choices.iter().map(|c| (c.1, c.2)).collect::<Vec<_>>(),
        wanted_choices(app),
        "{at}: the prompt's cards"
    );
    for &(e, _, card, r) in &choices {
        assert!(
            near(r.size(), hand_size),
            "{at}: card {card:?} of the prompt is {:?}, my hand's are {hand_size:?}",
            r.size()
        );
        let v = visible(app, e);
        if v.width() <= 0.5 || v.height() <= 0.5 {
            continue;
        }
        assert!(
            inside(column, v),
            "{at}: card {card:?} at {v:?} leaves the left column {column:?}"
        );
        for m in mat_cards.iter().chain(&hand_cards) {
            assert!(!overlap(v, *m), "{at}: card {card:?} at {v:?} covers {m:?}");
        }
    }

    // The prompt's words, buttons and cards lie clear of each other.
    let prompt = one::<CenterPrompt>(app);
    let menus = entities::<With<CardMenu>>(app);
    let slots: Vec<Entity> = choices
        .iter()
        .map(|c| app.world().get::<ChildOf>(c.0).expect("a slot").parent())
        .collect();
    let mut q = app.world_mut().query_filtered::<(Entity, Option<&Text>), Or<(
        With<Text>,
        With<bevy::ui_widgets::Button>,
    )>>();
    let found: Vec<(Entity, String)> = q
        .iter(app.world())
        .map(|(e, t)| (e, t.map_or_else(String::new, |t| t.0.clone())))
        .collect();
    let buttons_in_prompt: Vec<Entity> = found
        .iter()
        .filter(|(e, _)| app.world().get::<bevy::ui_widgets::Button>(*e).is_some())
        .map(|&(e, _)| e)
        .collect();
    let mut parts: Vec<(String, Rect)> = choices
        .iter()
        .map(|c| (format!("card {:?}", c.2), visible(app, c.0)))
        .collect();
    for (e, words) in found {
        let mine = under(app, e, prompt)
            && !slots.iter().any(|&s| under(app, e, s))
            && !menus.iter().any(|&m| under(app, e, m))
            && !buttons_in_prompt.iter().any(|&b| under(app, e, b));
        if mine {
            let name = if words.is_empty() {
                format!("the button {:?}", texts_under(app, e))
            } else {
                format!("{words:?}")
            };
            parts.push((name, visible(app, e)));
        }
    }
    parts.retain(|(_, r)| r.width() > 0.5 && r.height() > 0.5);
    for (i, (a, ra)) in parts.iter().enumerate() {
        for (b, rb) in &parts[i + 1..] {
            assert!(
                !overlap(*ra, *rb),
                "{at}: in the prompt, {a} at {ra:?} lies over {b} at {rb:?}"
            );
        }
    }

    let mut q = app
        .world_mut()
        .query_filtered::<Entity, (With<bevy::ui_widgets::Button>, Without<CardNode>)>();
    let buttons: Vec<Entity> = q.iter(app.world()).collect();
    for b in buttons {
        if under(app, b, column_entity) && !menus.iter().any(|&m| under(app, b, m)) {
            let r = rect(app, b);
            assert!(
                inside(column, r) && whole(app, b),
                "{at}: a button at {r:?}, showing {:?}, isn't whole in the left column \
                 {column:?}: {:?}",
                visible(app, b),
                texts_under(app, b)
            );
        }
    }
    if let Some(end) = board_end_turn(app) {
        assert!(
            under(app, end, column_entity),
            "{at}: End turn is in the left column"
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
}

/// What a walk of the left column met, by kind, while I decided.
#[derive(Default)]
struct Kinds {
    trays: usize,
    resolving: usize,
    put_backs: usize,
}

/// Walks `games` in a window of `shape`, checking the left column at every position.
fn walk_the_column(shape: Shape, games: &[(&str, &str, u64)]) -> (Kinds, Met) {
    let mut kinds = Kinds::default();
    let mut met = Met::default();
    walk_in(shape, games, |app| {
        let board = play(app).session.board(false);
        check_left(app, shape, &mut met);
        if board.my_decision {
            kinds.trays += usize::from(board.tray.is_some());
            kinds.resolving += usize::from(board.resolving.is_some());
            kinds.put_backs += usize::from(board.arrange.is_some());
        }
    });
    (kinds, met)
}

/// The left column fits windows from 16:10 down to 5:4, and a wide one: the same checks as at
/// 1280×800, with everything in it grown with the window as far as its width allows.
#[test]
fn the_left_column_fits_every_window() {
    for shape in OTHER_SHAPES {
        let (kinds, met) = walk_the_column(shape, &MORE_GAMES);
        assert!(
            kinds.trays > 0 && kinds.put_backs > 0,
            "{shape:?}: trays {}, put-backs {}",
            kinds.trays,
            kinds.put_backs
        );
        assert!(met.end_turn > 0, "{shape:?}: End turn never showed");
    }
}

/// Ruling R31: while the bot decides, nothing of its effect shows as cards I pick from; the card
/// it is resolving shows in the prompt, at `SHOWN` size or larger (ruling R52), and my hand holds
/// only my hand.
#[test]
fn the_bots_choices_stay_off_my_screen() {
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
        check_left(app, SMALLEST, &mut met);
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
        // The prompt shows the card resolving and no other card: not the tray.
        let prompt = one::<CenterPrompt>(app);
        let held = cards_under(app, prompt);
        let want: Vec<Option<Uid>> = board.resolving.iter().map(|b| b.uid).collect();
        assert_eq!(
            held.iter().map(|c| c.1).collect::<Vec<_>>(),
            want,
            "{at}: the prompt shows only the card resolving"
        );
        for c in &held {
            assert!(
                c.3.height() >= SHOWN_HEIGHT - 0.5,
                "{at}: the card resolving is {:?} in the prompt",
                c.3
            );
        }
    });
    assert!(resolving > 0, "the bot resolved effects {resolving} times");
    assert!(trays > 0, "the bot's effects showed a tray {trays} times");
}

/// A game at a decision of mine where a card of the tray has an option that adds it to my hand
/// or plays it: buggy_user for me against rocks, my picks random.
fn tray_choice(app: &App) -> Session {
    let db = app.world().resource::<optcg_app::Library>().db.clone();
    for seed in 1..200 {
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
                    let tray: Vec<Uid> = board
                        .tray
                        .iter()
                        .flat_map(|t| &t.cards)
                        .filter_map(|b| b.uid)
                        .collect();
                    let found = s.options().into_iter().find(|o| {
                        o.card.is_some_and(|u| tray.contains(&u))
                            && (o.label.starts_with("Add ") || o.label.starts_with("Play "))
                    });
                    if found.is_some() {
                        return s;
                    }
                    let n = u32::try_from(s.options().len()).expect("few options");
                    let pick = rng.below(n) as usize;
                    s.choose(s.serial(), pick).expect("an offered option plays");
                }
                Waiting::Bot => {
                    s.bot_move();
                }
                Waiting::Over(_) => break,
            }
        }
    }
    panic!("no game of 200 reached a tray card I can add or play");
}

/// Triggers a widget's `Activate`, as a click does, and runs the update that follows.
fn activate(app: &mut App, entity: Entity) {
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity });
    app.update();
}

/// Rulings R52 and R21: a card of the prompt with options has the green outline, and a click
/// opens its menu above it, whole and inside the window, holding the card's option buttons; the
/// list that scrolls doesn't cut it. A button plays its option.
#[test]
fn choice_cards_open_their_menu() {
    let dir = TempDir::new("choice-menu");
    let mut app = layout_app(&dir.0);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).session = tray_choice(&app);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 2);
    // The rightmost tray card that I can add or play: its menu reaches past its list.
    let tray: Vec<Uid> = play(&app)
        .session
        .board(false)
        .tray
        .iter()
        .flat_map(|t| &t.cards)
        .filter_map(|b| b.uid)
        .collect();
    let choices = choice_cards(&mut app);
    let (card, option) = play(&app)
        .session
        .options()
        .into_iter()
        .filter(|o| {
            o.card.is_some_and(|u| tray.contains(&u))
                && (o.label.starts_with("Add ") || o.label.starts_with("Play "))
        })
        .map(|o| {
            let card = choices
                .iter()
                .find(|c| c.1 == o.card)
                .expect("the tray card is in the prompt");
            (*card, o)
        })
        .max_by(|a, b| a.0.3.min.x.total_cmp(&b.0.3.min.x))
        .expect("a tray card to add or play");
    let (uid, index) = (option.card.expect("names a card"), option.index);
    let outline = app.world().get::<Outline>(card.0).expect("an outline");
    assert_eq!(
        outline.color,
        optcg_app::style::ACTIONABLE,
        "a card with options has the green outline"
    );

    activate(&mut app, card.0);
    app.update();
    // The click redrew the board.
    let card = choice_cards(&mut app)
        .into_iter()
        .find(|c| c.1 == Some(uid))
        .expect("still in the prompt");
    let menu = entities::<With<CardMenu>>(&mut app);
    assert_eq!(menu.len(), 1, "one menu opens");
    let menu = menu[0];
    assert_eq!(app.world().get::<CardMenu>(menu).map(|m| m.uid), Some(uid));
    let (m, c) = (rect(&app, menu), card.3);
    assert!(m.max.y <= c.min.y + 0.5, "the menu {m:?} opens above {c:?}");
    assert!(inside(WINDOW, m), "the menu {m:?} is inside the window");
    let list = rect_of::<ChoiceList>(&mut app);
    assert!(
        m.max.x > list.max.x,
        "the menu {m:?} reaches past its list {list:?}"
    );
    assert!(
        whole(&app, menu),
        "nothing cuts the menu: {:?}",
        visible(&app, menu)
    );
    let mut want: Vec<usize> = play(&app)
        .session
        .options()
        .iter()
        .filter(|o| o.card == Some(uid))
        .map(|o| o.index)
        .collect();
    want.sort();
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let buttons: Vec<(Entity, usize)> = q.iter(app.world()).map(|(e, b)| (e, b.index)).collect();
    let mut held: Vec<usize> = buttons
        .iter()
        .filter(|(e, _)| under(&app, *e, menu))
        .map(|&(_, i)| i)
        .collect();
    held.sort();
    assert_eq!(held, want, "the menu holds the card's options");
    assert_eq!(
        buttons.iter().filter(|&&(_, i)| i == index).count(),
        1,
        "{} has one button",
        option.label
    );
    let button = buttons
        .iter()
        .find(|&&(_, i)| i == index)
        .map(|&(e, _)| e)
        .expect("its button");

    let card_idx = card.2;
    let now = serial(&app);
    let in_hand = |app: &App| {
        let board = play(app).session.board(false);
        board.me.hand.iter().filter(|b| b.card == card_idx).count()
            + board
                .me
                .characters
                .iter()
                .filter(|b| b.card == card_idx)
                .count()
    };
    let before = in_hand(&app);
    activate(&mut app, button);
    assert_eq!(serial(&app), now + 1, "{} was played", option.label);
    let line = format!("You: {}", option.label);
    assert!(
        play(&app).session.log().iter().any(|l| l.text == line),
        "the log says {line:?}"
    );
    assert_eq!(
        in_hand(&app),
        before + 1,
        "{} is in my hand or on my field now",
        option.label
    );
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

/// The middle of the left column, between the hands, that the prompt sits in.
fn prompt_room(app: &mut App) -> Rect {
    let prompt = one::<CenterPrompt>(app);
    rect(
        app,
        app.world().get::<ChildOf>(prompt).expect("placed").parent(),
    )
}

/// A put-back shows every card whole without scrolling, with my hand and its button, in each
/// window from 1280×800 to 1280×1024 and wide. The decks put back four cards at most; the prompt
/// also keeps room for a fifth.
#[test]
fn a_put_back_shows_every_card() {
    let dir = TempDir::new("put-back-four");
    let probe = layout_app(&dir.0);
    let session = put_back_of_four(&probe);
    for shape in std::iter::once(SMALLEST).chain(OTHER_SHAPES) {
        let mut app = layout_app_sized(&dir.0, shape.0);
        let setup = setup(&app, First::Me, 1);
        send(&mut app, UiCommand::Start(setup));
        updates(&mut app, 2);
        play_mut(&mut app).session = Session::resume(
            app.world().resource::<optcg_app::Library>().db.clone(),
            session.playtest().clone(),
        )
        .expect("the game resumes");
        play_mut(&mut app).dirty = true;
        updates(&mut app, 3);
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
        let choices = choice_cards(&mut app);
        let mut cards = Vec::new();
        for &uid in &put_back {
            let c = choices
                .iter()
                .find(|c| c.1 == Some(uid))
                .expect("in the prompt");
            assert!(
                whole(&app, c.0),
                "{at}: card {uid} shows {:?} of {:?}",
                visible(&app, c.0),
                c.3
            );
            cards.push(c.3);
        }
        let button = one::<PutBackButton>(&mut app);
        let r = rect(&app, button);
        assert!(
            whole(&app, button) && inside(shape.rect(), r),
            "{at}: the button shows {:?} of {r:?}",
            visible(&app, button)
        );
        check_left(&mut app, shape, &mut Met::default());

        // Room for a fifth card: the last row has room beside its card, or the prompt has room
        // for one more row.
        let last = *cards.last().expect("cards");
        let list = rect_of::<ChoiceList>(&mut app);
        let gap = cards[1].min.x - cards[0].max.x;
        let beside = last.max.x + gap + last.width() <= list.max.x + 0.5;
        let room = prompt_room(&mut app);
        let prompt = rect_of::<CenterPrompt>(&mut app);
        let spare = room.height() - prompt.height();
        let row = last.height() + gap;
        assert!(
            beside || spare >= row - 0.5,
            "{at}: room for a fifth card: {spare} spare, a row takes {row}"
        );
    }
}

/// Ruling R52: the prompt sits in the middle of the left column, between the two hands, and each
/// of its lines in the middle of the prompt, with or without a card resolving.
#[test]
fn the_center_prompt_is_centered() {
    let (mut checked, mut with_card) = (0, 0);
    walk(&GAMES, |app| {
        let at = format!("move {}", serial(app));
        let prompt_entity = one::<CenterPrompt>(app);
        let prompt = rect(app, prompt_entity);
        let column = rect_of::<LeftColumn>(app);
        assert!(
            (prompt.center().x - column.center().x).abs() <= 2.0,
            "{at}: the prompt {prompt:?} is centered in the left column {column:?}"
        );
        let (bots_hand, mine) = (rect_of::<BotHand>(app), rect_of::<MyHand>(app));
        assert!(
            bots_hand.max.y <= prompt.min.y + 0.5 && prompt.max.y <= mine.min.y + 0.5,
            "{at}: the prompt {prompt:?} is between the bot's hand {bots_hand:?} and mine {mine:?}"
        );
        let column = one::<PromptLines>(app);
        let lines = children_of(app, column);
        assert!(!lines.is_empty(), "{at}: the prompt has lines");
        for line in lines {
            let r = rect(app, line);
            assert!(
                (r.center().x - prompt.center().x).abs() <= 2.0,
                "{at}: the line {:?} at {r:?} is centered in the prompt {prompt:?}",
                texts_under(app, line)
            );
        }
        with_card += usize::from(!cards_under(app, prompt_entity).is_empty());
        checked += 1;
    });
    assert!(checked >= 200, "{checked} positions checked");
    assert!(with_card > 0, "a card resolving showed in the prompt");
}

fn children_of(app: &App, entity: Entity) -> Vec<Entity> {
    app.world()
        .get::<Children>(entity)
        .map(|c| c.iter().collect())
        .unwrap_or_default()
}

/// Rulings R34 and R52: my card resolving is the prompt's first card, at hand size, ahead of the
/// tray or the put-back, and not in my hand. At game over no card resolving shows.
#[test]
fn my_resolving_card_leads_the_prompt() {
    let (mut mine, mut with_choices) = (0, 0);
    walk(&MORE_GAMES, |app| {
        let board = play(app).session.board(false);
        let Some(uid) = board.resolving.as_ref().and_then(|b| b.uid) else {
            return;
        };
        if !board.my_decision {
            return;
        }
        let at = format!("move {}", serial(app));
        let choices = choice_cards(app);
        assert_eq!(
            choices.first().map(|c| c.1),
            Some(Some(uid)),
            "{at}: my card resolving is the prompt's first card"
        );
        assert_eq!(
            choices.iter().filter(|c| c.1 == Some(uid)).count(),
            1,
            "{at}: once"
        );
        let c = choices[0].3;
        assert!(near(c.size(), HAND), "{at}: the card is {c:?}");
        let hand = one::<MyHand>(app);
        let in_hand = cards_under(app, hand)
            .iter()
            .filter(|c| c.1 == Some(uid))
            .count();
        let held = board.me.hand.iter().filter(|b| b.uid == Some(uid)).count();
        assert_eq!(in_hand, held, "{at}: and not in my hand");
        check_left(app, SMALLEST, &mut Met::default());
        mine += 1;
        with_choices += usize::from(board.tray.is_some() || board.arrange.is_some());
    });
    assert!(mine > 0, "a card of mine resolved");
    assert!(
        with_choices > 0,
        "a tray or put-back showed after it meanwhile"
    );

    // Conceding mid-effect ends the game with a card still resolving: none shows.
    let dir = TempDir::new("resolving-over");
    let mut app = layout_app(&dir.0);
    let setup = setup(&app, First::Me, 1);
    send(&mut app, UiCommand::Start(setup));
    updates(&mut app, 2);
    play_mut(&mut app).session = tray_choice(&app);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 2);
    assert!(play(&app).session.board(false).resolving.is_some());
    send(&mut app, UiCommand::Concede);
    updates(&mut app, 2);
    assert!(matches!(play(&app).session.waiting(), Waiting::Over(_)));
    assert!(
        play(&app).session.board(false).resolving.is_some(),
        "the effect never ended"
    );
    let prompt = one::<CenterPrompt>(&mut app);
    assert!(
        cards_under(&mut app, prompt).is_empty(),
        "at game over no card resolving shows"
    );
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
            assert!(
                peek >= 20.0 - 0.5,
                "{at}: {whose:?}'s DON!! peek out {peek}"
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

/// The put-back cards as drawn, row by row and left to right: each card's slot, its uid and its
/// slot's place.
fn put_back_slots(app: &mut App) -> Vec<(Entity, Uid, Rect)> {
    let mut q = app.world_mut().query::<(Entity, &PutBackCard)>();
    let cards: Vec<(Entity, Uid)> = q.iter(app.world()).map(|(e, c)| (e, c.0)).collect();
    let mut row: Vec<(Entity, Uid, Rect)> = cards
        .into_iter()
        .map(|(e, uid)| {
            let slot = app.world().get::<ChildOf>(e).expect("a slot").parent();
            (e, uid, rect(app, slot))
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

/// Leaders and a filler card for the positions built for one test.
const LEADERS: [&str; 2] = ["OP17-039", "OP09-042"];
const FILLER: &str = "OP17-045";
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
    let db = app.world().resource::<optcg_app::Library>().db.clone();
    let scenario = Scenario::new(db, LEADERS)
        .deck(Seat::P0, &[FILLER; 10])
        .deck(Seat::P1, &[FILLER; 10]);
    play_mut(&mut app).session = Session::around(build(scenario).build(), Seat::P0);
    play_mut(&mut app).speed = BotSpeed::Step;
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    app
}

/// The mat card's size at 1280×800 (ruling R51), as measured: two mats of three rows share the
/// height, and five Characters lying sideways fit between the outer columns of a mat beside the
/// left column. At least 74×102, about 77×106.
const MAT_CARD: Vec2 = Vec2::new(77.0, 106.0);
const LEAST_MAT_CARD: Vec2 = Vec2::new(74.0, 102.0);
/// The most room between the two mats at 1280×800 (ruling R47).
const MATS_GAP: f32 = 16.0;

/// Ruling R51: at 1280×800 every card on the mats is one size, `MAT_CARD`: the Characters, the
/// Leader, the Stage, the cost-area DON!!, the Deck, the Trash's top card and the Life cards
/// (sideways). The two mats fill the table's height, top to bottom, with at most `MATS_GAP`
/// between them.
#[test]
fn mat_cards_fill_the_height() {
    let mut seen = [0usize; 7];
    walk(&GAMES, |app| {
        let at = format!("move {}", serial(app));
        let menus = entities::<With<CardMenu>>(app);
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
        let column = one::<LeftColumn>(app);
        let table = rect(
            app,
            app.world().get::<ChildOf>(column).expect("placed").parent(),
        );
        let gap = mine.min.y - bots.max.y;
        assert!(
            (0.0..=MATS_GAP + 0.5).contains(&gap),
            "{at}: the gap between the mats is {gap}"
        );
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

/// Rulings R47 and R50, at one position: the left column left of both mats, the bot's mat over
/// mine. My mat has, from the center out, the Characters, the Leader row and the DON!! row. The
/// Leader row holds the Leader, with the Stage right of it and nothing left of it. The DON!! row
/// holds the DON!! deck at the Life end and the Cost area past it. Life is on the left, the Deck
/// and the Trash on the right, the Deck over the Trash. The bot's mat is mine turned around.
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
        assert!(
            (stage.center().y - leader.center().y).abs() <= 1.0,
            "{whose:?}: the Stage {stage:?} is in the Leader's row {leader:?}"
        );
        assert!(
            (don_deck.center().y - cost.center().y).abs() <= 1.0,
            "{whose:?}: the DON!! deck {don_deck:?} is in the Cost area's row {cost:?}"
        );
        for (name, r) in [("Cost area", cost), ("DON!! deck", don_deck)] {
            assert!(
                r.max.y <= leader.min.y + 0.5 || r.min.y >= leader.max.y - 0.5,
                "{whose:?}: the {name} {r:?} is out of the Leader's row {leader:?}"
            );
        }
        assert!(
            before_across(leader, stage),
            "{whose:?}: the Stage is past the Leader"
        );
        assert!(
            before_across(don_deck, cost),
            "{whose:?}: the DON!! deck is at the Cost area's Life end"
        );
        for r in [chars, leader, stage, cost, don_deck, deck, trash] {
            assert!(
                before_across(life, r),
                "{whose:?}: Life is at the near side"
            );
        }
        for r in [chars, leader, stage, cost, don_deck] {
            assert!(
                before_across(r, deck) && before_across(r, trash),
                "{whose:?}: the Deck and Trash are at the far side"
            );
        }
        assert!(
            before_down(deck, trash),
            "{whose:?}: the Deck is over the Trash"
        );
    }
    let column = rect_of::<LeftColumn>(&mut app);
    assert!(
        column.max.x <= bots.min.x + 0.5 && column.max.x <= mine.min.x + 0.5,
        "the left column {column:?} is left of the mats {bots:?} {mine:?}"
    );
}

/// One mat card box and the boxes of a zone, for the side-column checks: the zone's own box and
/// those of its cards.
fn zone_boxes(app: &mut App, whose: Whose, name: ZoneName) -> Vec<Rect> {
    let zone = zone_of(app, whose, name);
    let menus = entities::<With<CardMenu>>(app);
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

/// Rulings R42 and R50, over walked games in windows from 1280×800 to 5:4 and wide: each mat has
/// an outer column on each side running its full height, all three rows, as wide as each other,
/// so both Leaders sit in the middle of the mats. Life is in one; the Deck and the Trash in the
/// other, the Deck nearer the center. No Character, Leader, Stage, Cost area or DON!! deck reaches
/// into them. Every window also passes `check_in`.
#[test]
fn the_mat_has_tall_side_columns() {
    use ZoneName::*;
    let mut checked = 0;
    for shape in std::iter::once(SMALLEST).chain(OTHER_SHAPES) {
        walk_in(shape, &GAMES, |app| {
            let at = format!("{:?} move {}", shape.0, serial(app));
            let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
            let table_middle = mine.center().x;
            let center = (bots.max.y + mine.min.y) / 2.0;
            for (whose, m) in [(Whose::Mine, mine), (Whose::Bots, bots)] {
                let mut middle = Vec::new();
                for name in [Characters, Leader, Stage, CostArea, DonDeck] {
                    middle.extend(zone_boxes(app, whose, name));
                }
                for name in [Life, Deck, Trash] {
                    for o in zone_boxes(app, whose, name) {
                        for b in &middle {
                            assert!(
                                o.max.x <= b.min.x + 0.5 || o.min.x >= b.max.x - 0.5,
                                "{at}: {whose:?}'s {name:?} box {o:?} reaches over {b:?}"
                            );
                        }
                    }
                }
                let life = zone_rect(app, whose, Life);
                let rows = [Characters, Leader, CostArea].map(|name| zone_rect(app, whose, name));
                let (top, bottom) = (
                    rows.iter().map(|r| r.min.y).fold(f32::MAX, f32::min),
                    rows.iter().map(|r| r.max.y).fold(f32::MIN, f32::max),
                );
                assert!(
                    life.min.y <= top + 0.5 && life.max.y >= bottom - 0.5,
                    "{at}: {whose:?}'s Life column {life:?} runs past all three rows, {top} to \
                     {bottom}"
                );
                assert!(
                    life.height() >= 0.9 * m.height() - 0.5,
                    "{at}: {whose:?}'s Life column is {} of the mat's {}",
                    life.height(),
                    m.height()
                );
                let (deck, trash) = (zone_rect(app, whose, Deck), zone_rect(app, whose, Trash));
                assert!(
                    (deck.center().y - center).abs() < (trash.center().y - center).abs(),
                    "{at}: {whose:?}'s Deck {deck:?} is nearer the center than its Trash {trash:?}"
                );
                let left = middle.iter().map(|b| b.min.x).fold(f32::MAX, f32::min) - m.min.x;
                let right = m.max.x - middle.iter().map(|b| b.max.x).fold(f32::MIN, f32::max);
                assert!(
                    (left - right).abs() <= 1.0,
                    "{at}: {whose:?}'s outer columns are {left} and {right} wide"
                );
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
/// on each mat: the DON!! deck pile and every cost-area DON!! lie in the mat's outer row, past the
/// Leader row and clear of it and of both outer columns, the pile at the Life end. Each DON!!
/// shows at least 30 points of its own width at 1280×800 and 20 in every other window checked.
/// The Leader row holds only the Leader, in the middle, and the Stage past it.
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
                let outer = [Life, Deck, Trash].map(|name| zone_rect(&mut app, whose, name));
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
                        ("the Deck", outer[1]),
                        ("the Trash", outer[2]),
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
                }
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
                let band = Rect::new(m.min.x, leader_zone.min.y, m.max.x, leader_zone.max.y);
                for name in [Characters, CostArea, DonDeck] {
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

/// Ruling R45: the Life cards lie sideways up the outer column. Five run at least 85% of the
/// mat's height; eight each show at least a 12-point strip; one is one card. The top card, drawn
/// over the others, shows whole at the outer end: the bottom of my mat, the top of the bot's. The
/// count stays. Both mats.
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
            let m = mat(&mut app, whose);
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
                    span >= 0.85 * m.height() - 0.5,
                    "{at}: the stack runs {span} of the mat's {}",
                    m.height()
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

/// Lets picking see the board as a window would: it works out which nodes show, so the pointer
/// can be over them, and a button turns a click into `Activate`.
fn pickable(app: &mut App) {
    app.init_asset::<bevy::mesh::Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .add_plugins((
            bevy::camera::visibility::VisibilityPlugin,
            bevy::ui_widgets::ButtonPlugin,
        ));
}

/// The mouse does `action` at `at`, in points, as the window reports it; then the updates that
/// follow run.
fn mouse(app: &mut App, at: Vec2, action: bevy::picking::pointer::PointerAction) {
    use bevy::picking::pointer::{PointerId, PointerInput};
    app.world_mut()
        .write_message(PointerInput::new(PointerId::Mouse, location(at), action));
    updates(app, 2);
}

/// What the mouse is over now.
fn under_mouse(app: &App) -> Vec<Entity> {
    use bevy::picking::pointer::PointerId;
    app.world()
        .resource::<bevy::picking::hover::HoverMap>()
        .get(&PointerId::Mouse)
        .map(|hits| hits.keys().copied().collect())
        .unwrap_or_default()
}

/// Moves the mouse to `at` and says whether it is over `target` or a node inside it.
fn reaches(app: &mut App, at: Vec2, target: Entity) -> bool {
    use bevy::picking::pointer::PointerAction;
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    under_mouse(app)
        .into_iter()
        .any(|e| e == target || under(app, e, target))
}

/// A primary click at `at`, where the mouse already is.
fn click_at(app: &mut App, at: Vec2) {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    mouse(app, at, PointerAction::Press(PointerButton::Primary));
    mouse(app, at, PointerAction::Release(PointerButton::Primary));
}

/// The card the Card section shows.
fn card_shown(app: &mut App) -> Option<CardIdx> {
    let mut q = app.world_mut().query::<&CardSection>();
    q.single(app.world()).expect("one card section").shown()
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

/// The right column: the panel that holds the Card section.
fn right_column(app: &mut App) -> Rect {
    let mut at = one::<CardSection>(app);
    for _ in 0..3 {
        at = app.world().get::<ChildOf>(at).expect("placed").parent();
    }
    rect(app, at)
}

/// The top bar: the board's first part.
fn top_bar(app: &mut App) -> Rect {
    let mut q = app
        .world_mut()
        .query_filtered::<&Children, With<optcg_app::BoardRoot>>();
    let bar = q.single(app.world()).expect("one board")[0];
    rect(app, bar)
}

/// Ruling R47, over walked games at 1280×800, taller and wider: the bot's hand, the prompt and my
/// hand lie top to bottom in a left column left of both mats, clear of the top bar, the mats and
/// the right column. The bot's mat is over mine, and nothing is under my mat but the window's
/// edge. At 1280×800 the mats meet with at most `MATS_GAP` between them.
#[test]
fn the_screen_has_three_columns() {
    let mut checked = 0;
    for shape in [SMALLEST, OTHER_SHAPES[0], OTHER_SHAPES[2]] {
        walk_in(shape, &GAMES, |app| {
            let at = format!("{:?} move {}", shape.0, serial(app));
            let column = rect_of::<LeftColumn>(app);
            let (bots, mine) = (mat(app, Whose::Bots), mat(app, Whose::Mine));
            let parts = [
                ("the bot's hand", rect_of::<BotHand>(app)),
                ("the prompt", rect_of::<CenterPrompt>(app)),
                ("my hand", rect_of::<MyHand>(app)),
            ];
            for (name, r) in parts {
                assert!(
                    inside(column, r),
                    "{at}: {name} {r:?} lies in the left column {column:?}"
                );
            }
            for pair in parts.windows(2) {
                assert!(
                    pair[0].1.max.y <= pair[1].1.min.y + 0.5,
                    "{at}: {} {:?} is over {} {:?}",
                    pair[0].0,
                    pair[0].1,
                    pair[1].0,
                    pair[1].1
                );
            }
            assert!(
                column.max.x <= bots.min.x + 0.5 && column.max.x <= mine.min.x + 0.5,
                "{at}: the left column {column:?} is left of the mats {bots:?} {mine:?}"
            );
            let (bar, right) = (top_bar(app), right_column(app));
            for (name, r) in [
                ("the top bar", bar),
                ("the right column", right),
                ("the bot's mat", bots),
                ("my mat", mine),
            ] {
                assert!(
                    !overlap(column, r),
                    "{at}: the left column {column:?} reaches {name} {r:?}"
                );
            }
            assert!(
                bots.max.y <= mine.min.y + 0.5,
                "{at}: the bot's mat {bots:?} is over mine {mine:?}"
            );
            let edge = shape.rect().max.y;
            assert!(
                edge - mine.max.y <= 4.0,
                "{at}: under my mat {mine:?} is only the window's edge {edge}"
            );
            if shape.0 == SMALLEST.0 {
                let gap = mine.min.y - bots.max.y;
                assert!(gap <= MATS_GAP + 0.5, "{at}: the mats are {gap} apart");
            }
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

/// The bot's hand at one position (ruling R48): one back or one face per card it holds, each at
/// least hand size, all inside the left column; the cards I know face up, tagged "Known"; the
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
    let column = rect_of::<LeftColumn>(app);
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
            "{at}: a card of the bot's hand {r:?} leaves the left column {column:?}"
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

/// Ruling R48: with 0, 1, 5 and 10 cards in the bot's hand, one back per card, at least hand
/// size, inside the left column, and the count in big words. With show-everything on, its faces
/// instead, each shown in the Card section when hovered; a back shows nothing there. Over walked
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
        assert_eq!(
            card_shown(&mut app),
            None,
            "a back shows nothing in the Card section"
        );

        send(&mut app, UiCommand::ToggleShowAll);
        updates(&mut app, 2);
        check_bot_hand(&mut app);
        let hand = one::<BotHand>(&mut app);
        let faces = cards_under(&mut app, hand);
        let boxes: Vec<Entity> = faces.iter().map(|c| c.0).collect();
        for (i, at) in strip_middles(&app, &boxes).into_iter().enumerate() {
            assert!(
                reaches(&mut app, at, boxes[i]),
                "the mouse at {at} is over face {i}"
            );
            assert_eq!(
                card_shown(&mut app),
                Some(faces[i].2),
                "hovering face {i} shows it in the Card section"
            );
        }
    }
    let mut known = 0;
    walk(&MORE_GAMES, |app| known += check_bot_hand(app));
    assert!(known > 0, "a card of the bot's hand was known");
}

/// Ruling R49: with 1, 5, 7 and 10 cards in my hand at 1280×800, each shows at least 24 points of
/// its own width, all inside the left column, in one row or two. The mouse over what shows of each
/// shows it in the Card section, and a click there opens its menu.
#[test]
fn my_hand_fits_the_left_column() {
    let dir = TempDir::new("my-hand");
    const POOL: [&str; 10] = [
        "OP17-045", "OP17-052", "OP17-050", "OP08-051", "OP17-054", "OP17-046", "OP17-044",
        "OP17-049", "OP17-040", "OP17-048",
    ];
    let mut met = Met::default();
    for n in [1, 5, 7, 10] {
        let mut app = built(&dir.0, pickable, |s| s.hand(Seat::P0, &POOL[..n]));
        let at = format!("{n} cards");
        check_left(&mut app, SMALLEST, &mut met);
        let column = rect_of::<LeftColumn>(&mut app);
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
                    "{at}: {r:?} leaves the left column {column:?}"
                );
                let middle = strip_middles(&app, &boxes)[i];
                assert!(
                    reaches(&mut app, middle, card),
                    "{at}: the mouse at {middle} is over card {i} of row {row}"
                );
                assert_eq!(
                    card_shown(&mut app),
                    Some(idx),
                    "{at}: hovering it shows it"
                );
                click_at(&mut app, middle);
                assert_eq!(
                    play(&app).selected,
                    uid,
                    "{at}: a click there opens its menu"
                );
                send(&mut app, UiCommand::Deselect);
                updates(&mut app, 2);
            }
        }
    }
    assert!(met.two_rows > 0, "my hand took two rows");
    assert!(met.fanned > 0, "my hand's cards overlapped");
}

/// Mr. 3 (OP09-056), who looks at four cards: the biggest search the engine's decks show.
const SEARCHER: &str = "OP09-056";

/// A board at 1280×800 where I just played Mr. 3 from a hand of `hand` more cards, and decide what
/// to do with the four cards he shows me.
fn searching(dir: &std::path::Path, hand: usize, more: impl FnOnce(&mut App)) -> App {
    const POOL: [&str; 10] = [
        "OP17-045", "OP17-052", "OP17-050", "OP08-051", "OP17-054", "OP17-046", "OP17-044",
        "OP17-049", "OP17-040", "OP17-048",
    ];
    let mut cards = vec![SEARCHER];
    cards.extend(POOL.iter().cycle().take(hand));
    // Four Cross Guild cards on top of my deck, any of which he may add to my hand.
    let deck = [
        "ST25-002", "OP09-048", "ST25-005", "OP09-051", FILLER, FILLER, FILLER, FILLER,
    ];
    let mut app = built(dir, more, |s| {
        s.hand(Seat::P0, &cards)
            .deck(Seat::P0, &deck)
            .don(Seat::P0, 10, 0, 0)
    });
    let idx = app
        .world()
        .resource::<optcg_app::Library>()
        .db
        .idx(SEARCHER)
        .expect("Mr. 3 is a card");
    let searcher = play(&app)
        .session
        .board(false)
        .me
        .hand
        .iter()
        .find(|b| b.card == idx)
        .and_then(|b| b.uid)
        .expect("Mr. 3 in my hand");
    let options = play(&app).session.options();
    let play_him = options
        .iter()
        .find(|o| o.card == Some(searcher) && o.label.starts_with("Play"))
        .unwrap_or_else(|| panic!("Mr. 3 can be played: {options:?}"));
    let (now, index) = (serial(&app), play_him.index);
    send(&mut app, UiCommand::Choose { serial: now, index });
    updates(&mut app, 3);
    let board = play(&app).session.board(false);
    assert!(
        board.my_decision && board.tray.as_ref().is_some_and(|t| t.cards.len() == 4),
        "Mr. 3 shows me four cards: {:?}, {:?}",
        board.tray,
        play(&app).session.options()
    );
    app
}

/// Whether `entity`'s list shows all it holds: nothing to scroll.
fn fits(app: &App, list: Entity) -> bool {
    let node = app.world().get::<ComputedNode>(list).expect("laid out");
    node.content_size().y <= node.size().y + 0.5
}

/// Ruling R52, over walked games and in built searches: while I search, the card resolving, the
/// cards I look at or put back and the prompt's buttons lie in the left column between the bot's
/// hand and mine, cards at hand size, two to a row, clear of every mat card. With five cards in my
/// hand a search shows whole with no scrolling, with room for a fifth card. When there is less
/// room than the cards need, they scroll up and down: the last card can be scrolled whole into
/// view, and the words and the buttons stay in view.
#[test]
fn searching_sits_above_my_hand() {
    let (kinds, mut met) = walk_the_column(SMALLEST, &MORE_GAMES);
    assert!(kinds.trays > 0, "no tray in the prompt");
    assert!(kinds.resolving > 0, "no card of mine resolving");
    assert!(kinds.put_backs > 0, "no put-back in the prompt");
    assert!(met.end_turn > 0, "End turn never showed");

    // Four cards looked at, with five in my hand: all of it shows, and a fifth card would too.
    let dir = TempDir::new("search");
    let mut app = searching(&dir.0, 5, |app| {
        app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    });
    assert_eq!(play(&app).session.board(false).me.hand.len(), 5);
    check_left(&mut app, SMALLEST, &mut met);
    let list = one::<ChoiceList>(&mut app);
    assert!(fits(&app, list), "the search shows whole with no scrolling");
    let cards = choice_cards(&mut app);
    assert_eq!(cards.len(), 5, "the card resolving and the four looked at");
    for c in &cards {
        assert!(
            whole(&app, c.0),
            "card {:?} shows {:?}",
            c.3,
            visible(&app, c.0)
        );
    }
    assert!(
        (cards[1].3.center().y - cards[0].3.center().y).abs() < 1.0
            && cards[2].3.min.y > cards[1].3.max.y - 0.5,
        "two cards to a row: {:?}",
        cards.iter().map(|c| c.3).collect::<Vec<_>>()
    );
    let step = cards[1].3.min.x - cards[0].3.min.x;
    let last = cards[4].3;
    let inner = rect(&app, list);
    assert!(
        last.max.x + step <= inner.max.x + 0.5,
        "a fifth card fits beside the last {last:?} in {inner:?}"
    );
    let prompt = one::<CenterPrompt>(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, With<OptionButton>>();
    let buttons: Vec<Entity> = q.iter(app.world()).collect();
    let buttons: Vec<Entity> = buttons
        .into_iter()
        .filter(|&b| under(&app, b, prompt))
        .collect();
    assert!(!buttons.is_empty(), "the prompt has buttons");
    for &b in &buttons {
        assert!(whole(&app, b), "a button shows {:?}", visible(&app, b));
    }
    let step_words = one::<StepText>(&mut app);
    assert!(whole(&app, step_words), "the step's words show");

    // Done choosing: the four go back in an order I set, which shows whole too.
    let done = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| o.label == "Done choosing")
        .expect("Done choosing");
    let now = serial(&app);
    send(
        &mut app,
        UiCommand::Choose {
            serial: now,
            index: done.index,
        },
    );
    updates(&mut app, 3);
    let board = play(&app).session.board(false);
    assert!(
        board.arrange.as_ref().is_some_and(|a| a.cards.len() == 4),
        "a put-back of four"
    );
    check_left(&mut app, SMALLEST, &mut met);
    let list = one::<ChoiceList>(&mut app);
    assert!(
        fits(&app, list),
        "the put-back shows whole with no scrolling"
    );
    for c in choice_cards(&mut app) {
        assert!(
            whole(&app, c.0),
            "card {:?} shows {:?}",
            c.3,
            visible(&app, c.0)
        );
    }
    let button = one::<PutBackButton>(&mut app);
    assert!(whole(&app, button), "the put-back's button shows");

    // Less room: ten cards in my hand and show-everything's lists. The cards scroll.
    let mut app = searching(&dir.0, 10, |app| {
        app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
    });
    send(&mut app, UiCommand::ToggleShowAll);
    updates(&mut app, 3);
    check_left(&mut app, SMALLEST, &mut met);
    let list = one::<ChoiceList>(&mut app);
    assert!(!fits(&app, list), "the cards need more room than there is");
    let mut q = app.world_mut().query::<&bevy::ui_widgets::Scrollbar>();
    assert!(
        q.iter(app.world()).any(|b| b.target == list),
        "a scrollbar beside the cards"
    );
    let first = choice_cards(&mut app)[0].0;
    wheel(&mut app, first, Vec2::new(0.0, -10_000.0));
    updates(&mut app, 2);
    let list = one::<ChoiceList>(&mut app);
    let inner = rect(&app, list);
    let cards = choice_cards(&mut app);
    let last = cards.last().expect("cards");
    assert!(
        whole(&app, last.0) && inside(inner, last.3),
        "scrolled to the end, the last card {:?} shows whole in {inner:?}",
        last.3
    );
    let prompt = one::<CenterPrompt>(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, With<OptionButton>>();
    let buttons: Vec<Entity> = q.iter(app.world()).collect();
    for b in buttons.into_iter().filter(|&b| under(&app, b, prompt)) {
        assert!(
            whole(&app, b),
            "a button stays in view: {:?}",
            visible(&app, b)
        );
    }
    let step_words = one::<StepText>(&mut app);
    assert!(whole(&app, step_words), "the step's words stay in view");
    check_left(&mut app, SMALLEST, &mut met);
    // The scroll survives a redraw.
    let leader = play(&app)
        .session
        .board(false)
        .me
        .leader
        .uid
        .expect("my Leader");
    send(&mut app, UiCommand::Select(leader));
    updates(&mut app, 2);
    let cards = choice_cards(&mut app);
    let last = cards.last().expect("cards");
    assert!(
        whole(&app, last.0),
        "a redraw keeps the cards scrolled to the end"
    );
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

/// The open trash viewers: whose trash each shows.
fn viewers(app: &mut App) -> Vec<(Entity, Whose)> {
    let mut q = app.world_mut().query::<(Entity, &TrashViewer)>();
    q.iter(app.world()).map(|(e, v)| (e, v.0)).collect()
}

fn trash_pile(app: &mut App, whose: Whose) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &TrashPile)>();
    q.iter(app.world())
        .find(|(_, t)| t.0 == whose)
        .map(|(e, _)| e)
        .expect("a Trash pile")
}

/// The card boxes of the trash viewer in reading order: row by row, left to right.
fn viewer_cards(app: &mut App, viewer: Entity) -> Vec<(Entity, CardIdx, Rect)> {
    cards_under(app, viewer)
        .into_iter()
        .map(|(e, _, card, r)| (e, card, r))
        .collect()
}

/// Rulings R46 and R53: a click on a Trash pile opens a viewer that holds every card of that trash,
/// oldest first, at least hand size, under its title. It covers the middle column of both mats,
/// from the top of the bot's mat to the bottom of mine, and never the left column, the outer
/// columns, the top bar or the right column: both Trash piles, Lives and Decks, both hands and the
/// prompt with its buttons stay in view, and the mouse reaches the piles and the buttons. At
/// 1280×800 at least 30 cards show whole with no scrolling; the rest scroll up and down under the
/// wheel, beside a scrollbar, to the last card whole, and a redraw keeps the place. Escape closes
/// it once no menu is open, a click on the other pile switches to that trash, one on the same pile
/// closes it, and so do Close and the game's end.
#[test]
fn the_trash_viewer_shows_every_card() {
    let dir = TempDir::new("trash-viewer");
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
    assert!(viewers(&mut app).is_empty(), "no viewer until a click");
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    app.update();
    let open = viewers(&mut app);
    assert_eq!(open.len(), 1, "a click on my Trash opens one viewer");
    let (viewer, whose) = open[0];
    assert_eq!(whose, Whose::Mine);
    assert!(
        texts_under(&mut app, viewer).contains(&"Your trash (50), oldest first".to_owned()),
        "the title: {:?}",
        texts_under(&mut app, viewer)
    );
    let cards = viewer_cards(&mut app, viewer);
    assert_eq!(
        cards.iter().map(|c| c.1).collect::<Vec<_>>(),
        board.me.trash.iter().map(|b| b.card).collect::<Vec<_>>(),
        "one box per trash card, oldest first"
    );
    for &(_, _, r) in &cards {
        assert!(
            r.width() >= HAND.x - 0.5 && r.height() >= HAND.y - 0.5,
            "a card {r:?} is smaller than a hand card"
        );
    }
    let shown = cards.iter().filter(|&&(e, _, _)| whole(&app, e)).count();
    assert!(shown >= 30, "{shown} cards show whole with no scrolling");
    let (last, _, _) = *cards.last().expect("cards");
    assert!(
        !whole(&app, last),
        "the last card is past the end until scrolled"
    );

    let v = rect(&app, viewer);
    let (bots_mat, my_mat) = (mat(&mut app, Whose::Bots), mat(&mut app, Whose::Mine));
    assert!(
        v.min.y <= bots_mat.min.y + 0.5 && v.max.y >= my_mat.max.y - 0.5,
        "the viewer {v:?} runs from the top of the bot's mat {bots_mat:?} to the bottom of mine \
         {my_mat:?}"
    );
    let mut clear = vec![
        ("the top bar", top_bar(&mut app)),
        ("the right column", right_column(&mut app)),
        ("the left column", rect_of::<LeftColumn>(&mut app)),
    ];
    for w in [Whose::Mine, Whose::Bots] {
        for name in [ZoneName::Life, ZoneName::Deck, ZoneName::Trash] {
            let z = zone_rect(&mut app, w, name);
            assert!(
                z.min.x >= v.max.x - 0.5 || z.max.x <= v.min.x + 0.5,
                "{w:?}'s {name:?} {z:?} lies beside the viewer {v:?}"
            );
            clear.push(("an outer column", z));
        }
    }
    for (name, r) in clear {
        assert!(!overlap(v, r), "the viewer {v:?} leaves {name} {r:?} clear");
    }
    let (life, deck) = (
        zone_rect(&mut app, Whose::Mine, ZoneName::Life),
        zone_rect(&mut app, Whose::Mine, ZoneName::Deck),
    );
    assert!(
        v.min.x <= life.max.x + 16.0 && v.max.x >= deck.min.x - 16.0,
        "the viewer {v:?} spans the mats' middle column, from {life:?} to {deck:?}"
    );
    // The mouse reaches both piles and every button of the prompt.
    for w in [Whose::Mine, Whose::Bots] {
        let pile = trash_pile(&mut app, w);
        let at = rect(&app, pile).center();
        assert!(
            reaches(&mut app, at, pile),
            "the mouse reaches {w:?}'s Trash"
        );
    }
    let prompt = one::<CenterPrompt>(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, (With<bevy::ui_widgets::Button>, Without<CardNode>)>();
    let buttons: Vec<Entity> = q.iter(app.world()).collect();
    let buttons: Vec<Entity> = buttons
        .into_iter()
        .filter(|&b| under(&app, b, prompt))
        .collect();
    assert!(!buttons.is_empty(), "the prompt has a button");
    for b in buttons {
        let at = rect(&app, b).center();
        assert!(
            reaches(&mut app, at, b),
            "the mouse reaches the prompt's button {:?}",
            texts_under(&mut app, b)
        );
    }
    assert_eq!(viewers(&mut app).len(), 1, "the viewer stays open");

    let viewer = viewers(&mut app)[0].0;
    let list = one::<TrashList>(&mut app);
    let mut q = app.world_mut().query::<&bevy::ui_widgets::Scrollbar>();
    assert!(
        q.iter(app.world()).any(|b| b.target == list),
        "a scrollbar beside the cards"
    );
    let first = viewer_cards(&mut app, viewer)[0].0;
    wheel(&mut app, first, Vec2::new(0.0, -10_000.0));
    updates(&mut app, 2);
    let viewer = viewers(&mut app)[0].0;
    let cards = viewer_cards(&mut app, viewer);
    let (last, _, last_rect) = *cards.last().expect("cards");
    let list = rect_of::<TrashList>(&mut app);
    assert!(
        whole(&app, last) && inside(list, last_rect),
        "scrolled to the end, the last card {last_rect:?} shows whole in {list:?}: {:?}",
        visible(&app, last)
    );

    let leader = board.me.leader.uid.expect("my Leader");
    send(&mut app, UiCommand::Select(leader));
    updates(&mut app, 2);
    assert_eq!(
        entities::<With<CardMenu>>(&mut app).len(),
        1,
        "the Leader's menu opens"
    );
    let viewer = viewers(&mut app)[0].0;
    let (last, _, _) = *viewer_cards(&mut app, viewer).last().expect("cards");
    assert!(
        whole(&app, last),
        "the redraw keeps the viewer scrolled to its end: {:?}",
        visible(&app, last)
    );
    press_escape(&mut app);
    assert!(
        entities::<With<CardMenu>>(&mut app).is_empty(),
        "Escape closes the menu first"
    );
    assert_eq!(viewers(&mut app).len(), 1, "and leaves the viewer open");
    press_escape(&mut app);
    assert!(
        viewers(&mut app).is_empty(),
        "then Escape closes the viewer"
    );

    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    let other = trash_pile(&mut app, Whose::Bots);
    activate(&mut app, other);
    app.update();
    let open = viewers(&mut app);
    assert_eq!(
        open.iter().map(|v| v.1).collect::<Vec<_>>(),
        vec![Whose::Bots],
        "the bot's pile switches it"
    );
    let viewer = open[0].0;
    assert!(
        texts_under(&mut app, viewer).contains(&"The bot's trash (12), oldest first".to_owned())
    );
    assert_eq!(viewer_cards(&mut app, viewer).len(), 12);
    let other = trash_pile(&mut app, Whose::Bots);
    activate(&mut app, other);
    app.update();
    assert!(
        viewers(&mut app).is_empty(),
        "a click on the same pile closes it"
    );

    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    let viewer = viewers(&mut app)[0].0;
    let mut q = app.world_mut().query::<(Entity, &Text, &ChildOf)>();
    let close: Vec<(Entity, Entity)> = q
        .iter(app.world())
        .filter(|(_, t, _)| t.0 == "Close")
        .map(|(e, _, p)| (e, p.parent()))
        .collect();
    let close = close
        .into_iter()
        .find(|&(e, _)| under(&app, e, viewer))
        .map(|(_, button)| button)
        .expect("a Close button in the viewer");
    activate(&mut app, close);
    app.update();
    assert!(viewers(&mut app).is_empty(), "Close closes it");

    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    assert_eq!(viewers(&mut app).len(), 1);
    send(&mut app, UiCommand::Concede);
    updates(&mut app, 2);
    assert!(viewers(&mut app).is_empty(), "the game's end closes it");
}
