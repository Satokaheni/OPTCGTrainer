//! The card grid of the deck builder, and the small cards of the deck's rows. The grid spawns
//! only the rows in view, plus one above and one below, because the list has about 3,000 cards.

use std::collections::HashMap;

use bevy::input::keyboard::KeyCode;
use bevy::picking::events::{PointerClick, PointerPress};
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::{PointerButton, PointerId, PointerLocation};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, ScrollArea};
use optcg_cards::{CardDb, CardDef, CardIdx, DeckFormat, banned, idle_under};

use crate::deck_find::{color_word, works};

use crate::art::CardArt;
use crate::deck_screen::DeckCommand;
use crate::style;

/// The room between cards, in points.
pub const GAP: f32 = 8.0;
/// The least width of a card in the grid. A row holds as many as fit, and they grow to fill it.
pub const MIN_CELL: f32 = 88.0;
/// The height of the name under a card in the grid.
pub const CAPTION: f32 = 16.0;

/// The picture box's height for a card `w` points wide.
pub fn card_h(w: f32) -> f32 {
    (w * 167.0 / 120.0).round()
}

/// How many cards a row of `width` points holds, and how wide each is when they fill the row.
pub fn columns(width: f32) -> (usize, f32) {
    let cols = (((width + GAP) / (MIN_CELL + GAP)).floor() as usize).max(1);
    (cols, (width - GAP * (cols - 1) as f32) / cols as f32)
}

/// What a click on a card does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// A card in the list: a click adds one copy, shift and a click fills up to four. A Leader
    /// becomes the deck's.
    Grid,
    /// A card in the deck: a click takes one copy out, shift and a click takes them all out.
    Deck,
    /// The Leader: nothing a left click does.
    Leader,
    /// A small picture that only shows the card, in the list of decks.
    Thumb,
    /// A Leader shown large on Play vs AI, in its full-size picture. Nothing a left click does.
    Hero,
}

/// A card of the list.
#[derive(Component)]
pub struct GridCard(pub CardIdx);

/// A card in the deck's rows.
#[derive(Component)]
pub struct DeckRowCard(pub CardIdx);

/// The Leader's card in the deck's area.
#[derive(Component)]
pub struct LeaderCard;

/// A card's small picture in the list of decks.
#[derive(Component)]
pub struct ThumbCard;

/// The picture box of a card that has no picture yet, which `fill_pictures` gives its picture when
/// it arrives.
#[derive(Component)]
pub struct Pending(pub String);

/// On a picture box that waits for the full-size picture, not the grid's small one.
#[derive(Component)]
pub struct FullSize;

#[derive(Component)]
pub struct PlainFace;

/// A card of the deck that a problem points at.
#[derive(Component)]
pub struct MarkedCard;

/// A button of a card in the deck: one copy out (−) or one more (+).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StepButton {
    Less,
    More,
}

/// The pair of buttons on a card in the deck, which show while the pointer is over the card.
#[derive(Component)]
pub struct Steppers(pub Entity);

/// Shows the steppers on every card of the deck, pointer or not: for the screenshot flags.
#[derive(Resource, Default)]
pub struct SteppersOn(pub bool);

/// The last card a click acted on, where the pointer was and when: the second click of a double
/// click doesn't count when another card has moved under the pointer.
#[derive(Resource, Default)]
pub struct LastClick {
    card: Option<(CardIdx, Role)>,
    at: f32,
    pos: Option<Vec2>,
    /// When and where a click answered a question: the second click of a double click on its
    /// button doesn't reach the card behind it.
    answer: Option<(f32, Option<Vec2>)>,
}

impl LastClick {
    pub(crate) fn answered(&mut self, now: f32, pos: Option<Vec2>) {
        self.answer = Some((now, pos));
    }

    /// Whether a click here, now, is the second half of a double click on a button of a question
    /// or an offer: the pointer hasn't moved and half a second hasn't passed.
    pub(crate) fn follows_an_answer(&self, now: f32, pos: Option<Vec2>) -> bool {
        self.answer.is_some_and(|(at, then)| now - at < DOUBLE && matches!((pos, then), (Some(a), Some(b)) if a.distance(b) < 3.0))
    }
}

/// Where the mouse pointer is.
pub(crate) fn mouse_at(pointers: &Query<(&PointerId, &PointerLocation)>) -> Option<Vec2> {
    pointers.iter().find(|(id, _)| **id == PointerId::Mouse).and_then(|(_, p)| p.location.as_ref().map(|l| l.position))
}

/// Seconds in which a click on another card, at the same place, is the second click of a double
/// click.
const DOUBLE: f32 = 0.5;

/// Set on a card while the button held down on it is the right one, so the click that ends it only
/// reads the card.
#[derive(Component)]
pub struct RightDown;

/// A ribbon over the foot of a card, the lowest first.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ribbon {
    NotWorking,
    Idle,
    Banned,
    Misfit,
}

impl Ribbon {
    pub(crate) fn words(self) -> &'static str {
        match self {
            Ribbon::NotWorking => "Not working yet",
            Ribbon::Idle => "Does nothing with this Leader",
            Ribbon::Banned => "Banned",
            Ribbon::Misfit => "Doesn't fit this Leader",
        }
    }

    /// Four marks that can be told apart at a glance on a dark card: each is bright, and each is
    /// another color.
    pub(crate) fn fill(self) -> Color {
        match self {
            Ribbon::NotWorking => Color::srgba(0.62, 0.66, 0.86, 0.97),
            Ribbon::Idle => Color::srgba(0.97, 0.80, 0.25, 0.97),
            Ribbon::Banned => Color::srgba(0.85, 0.12, 0.12, 0.97),
            Ribbon::Misfit => Color::srgba(0.95, 0.45, 0.10, 0.97),
        }
    }

    fn ink(self) -> Color {
        match self {
            Ribbon::Banned => style::TEXT,
            _ => style::INK,
        }
    }

    fn size(self) -> f32 {
        match self {
            Ribbon::Idle => 9.5,
            _ => style::TINY,
        }
    }
}

/// A name that is cut with "…" to fit one line: `fit_labels` keeps cutting it until it does.
#[derive(Component)]
pub struct Fitted {
    full: String,
    shown: usize,
    room: f32,
}

impl Fitted {
    pub fn new(full: &str) -> Fitted {
        Fitted { full: full.to_owned(), shown: full.chars().count(), room: 0.0 }
    }
}

/// How a card is drawn.
pub struct Cell<'a> {
    pub def: &'a CardDef,
    pub card: CardIdx,
    pub width: f32,
    pub role: Role,
    pub idle: bool,
    /// Standard bans it: shown only when the list is asked to show banned cards, or in a deck.
    pub banned: bool,
    /// The Leader can't use it.
    pub misfit: bool,
    /// The name under the picture.
    pub caption: bool,
    /// The cost in a corner.
    pub cost: bool,
    /// How many copies, in a corner.
    pub count: Option<u8>,
    /// Ribbons that say it in words, else thin strips.
    pub words: bool,
    pub marked: bool,
}

/// A card a little darker: its art stays clear.
const DIM: Color = Color::srgba(0.0, 0.0, 0.06, 0.30);
const RIBBON: f32 = 15.0;
/// The height of a mark on a card too small for words.
pub(crate) const STRIP: f32 = 7.0;
/// The little − and + on a card in the deck.
const STEP: f32 = 20.0;

/// Draws one card as a button: its picture (or the plain card, while there is none), its ribbons
/// and badges, and its name.
pub fn spawn_cell(parent: &mut ChildSpawnerCommands, art: Option<&mut CardArt>, c: &Cell) {
    let id = c.def.id.clone();
    let hero = c.role == Role::Hero;
    let picture = art.and_then(|a| if hero { a.full(&id) } else { a.grid(&id) });
    let mut cell = parent.spawn((
        Button,
        Node {
            width: px(c.width),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            flex_shrink: 0.0,
            ..default()
        },
    ));
    match c.role {
        Role::Grid => cell.insert(GridCard(c.card)),
        Role::Deck => cell.insert((DeckRowCard(c.card), Hovered::default())),
        Role::Leader | Role::Hero => cell.insert(LeaderCard),
        Role::Thumb => cell.insert(ThumbCard),
    };
    if c.marked {
        cell.insert(MarkedCard);
    }
    let owner = cell.id();
    let card = c.card;
    let role = c.role;
    cell.observe(
        move |act: On<Activate>,
              keys: Res<ButtonInput<KeyCode>>,
              right: Query<(), With<RightDown>>,
              time: Res<Time<Real>>,
              pointers: Query<(&PointerId, &PointerLocation)>,
              mut last: ResMut<LastClick>,
              mut out: MessageWriter<DeckCommand>| {
            if right.contains(act.entity) {
                return;
            }
            let now = time.elapsed_secs();
            let pos = mouse_at(&pointers);
            let still = |then: Option<Vec2>| matches!((pos, then), (Some(a), Some(b)) if a.distance(b) < 3.0);
            let moved_under = last.card.is_some_and(|known| known != (card, role)) && now - last.at < DOUBLE && still(last.pos);
            let after_answer = last.follows_an_answer(now, pos);
            *last = LastClick { card: Some((card, role)), at: now, pos, answer: None };
            if moved_under || after_answer {
                return;
            }
            let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
            match (role, shift) {
                (Role::Grid, false) => out.write(DeckCommand::Add(card)),
                (Role::Grid, true) => out.write(DeckCommand::AddMany(card)),
                (Role::Deck, false) => out.write(DeckCommand::Remove(card)),
                (Role::Deck, true) => out.write(DeckCommand::RemoveAll(card)),
                (Role::Leader | Role::Thumb | Role::Hero, _) => return,
            };
        },
    );
    cell.observe(|press: On<PointerPress>, mut commands: Commands| {
        let mut cell = commands.entity(press.event_target());
        if press.button == PointerButton::Secondary {
            cell.insert(RightDown);
        } else {
            cell.remove::<RightDown>();
        }
    });
    cell.observe(move |click: On<PointerClick>, mut out: MessageWriter<DeckCommand>| {
        if click.button == PointerButton::Secondary {
            out.write(DeckCommand::Read(card));
        }
    });
    cell.with_children(|cell| {
        let mut pic = cell.spawn((
            Node {
                width: px(c.width),
                height: px(card_h(c.width)),
                border_radius: BorderRadius::all(px(if c.width > 70.0 { 5 } else { 3 })),
                overflow: Overflow::clip(),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(style::CARD_FACE),
            Pickable::IGNORE,
        ));
        if c.marked {
            pic.insert(Outline::new(px(2.5), px(0), style::POINTED));
        }
        let has_picture = picture.is_some();
        match picture {
            Some(handle) => {
                pic.insert(ImageNode::new(handle));
            }
            None => {
                pic.insert(Pending(id.clone()));
                if hero {
                    pic.insert(FullSize);
                }
            }
        }
        pic.with_children(|p| {
            if !has_picture {
                plain_face(p, c.def);
            }
            overlays(p, c, owner);
        });
        if c.caption {
            cell.spawn((
                Node { width: px(c.width), height: px(CAPTION - 2.0), overflow: Overflow::clip(), ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|t| {
                t.spawn((
                    style::text(c.def.name.clone(), style::TINY, style::TEXT),
                    TextLayout::no_wrap(),
                    Fitted::new(&c.def.name),
                    Pickable::IGNORE,
                ));
            });
        }
    });
}

/// The card with no picture: its color's stripe, its number and its name.
fn plain_face(p: &mut ChildSpawnerCommands, def: &CardDef) {
    let stripe = def.colors.first().map_or(style::MUTED, |c| style::card_color(color_word(*c)));
    p.spawn((
        PlainFace,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|f| {
        f.spawn((Node { width: percent(100), height: px(8), flex_shrink: 0.0, ..default() }, BackgroundColor(stripe)));
        f.spawn((
            Node { width: percent(90), margin: UiRect::top(px(18)), ..default() },
            style::centered(format!("{}\n{}", def.id, def.name), style::TINY, style::MUTED),
        ));
    });
}

/// The ribbons a card carries, the lowest first.
pub fn ribbons_of(c: &Cell) -> Vec<Ribbon> {
    let mut out = Vec::new();
    if !works(c.def) {
        out.push(Ribbon::NotWorking);
    }
    if c.idle {
        out.push(Ribbon::Idle);
    }
    if c.banned {
        out.push(Ribbon::Banned);
    }
    if c.misfit {
        out.push(Ribbon::Misfit);
    }
    out
}

fn overlays(p: &mut ChildSpawnerCommands, c: &Cell, owner: Entity) {
    if !works(c.def) {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(DIM),
            Pickable::IGNORE,
        ));
    }
    let ribbons = ribbons_of(c);
    if !ribbons.is_empty() {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(0),
                flex_direction: FlexDirection::ColumnReverse,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|stack| {
            for kind in ribbons {
                ribbon(stack, kind, c.words);
            }
        });
    }
    if c.cost {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(2),
                top: px(2),
                width: px(17),
                height: px(17),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(9)),
                ..default()
            },
            BackgroundColor(style::CHIP),
            Pickable::IGNORE,
            children![style::text(c.def.cost.max(0).to_string(), style::TINY, style::TEXT)],
        ));
    }
    if let Some(n) = c.count {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(2),
                top: px(2),
                padding: UiRect::axes(px(4), px(1)),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(style::CHIP),
            Pickable::IGNORE,
            children![style::text(format!("\u{d7}{n}"), style::SMALL, style::TEXT)],
        ));
    }
    if c.role == Role::Deck {
        p.spawn((
            Steppers(owner),
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(card_h(c.width) / 2.0 - STEP / 2.0),
                justify_content: JustifyContent::Center,
                column_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|s| {
            for (kind, symbol) in [(StepButton::Less, "\u{2212}"), (StepButton::More, "+")] {
                let card = c.card;
                s.spawn((
                    kind,
                    Button,
                    Node {
                        width: px(STEP),
                        height: px(STEP),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(STEP / 2.0)),
                        ..default()
                    },
                    BackgroundColor(style::CHIP),
                    Outline::new(px(1), px(0), style::TEXT),
                    children![style::centered(symbol, style::BODY, style::TEXT)],
                ))
                .observe(move |_: On<Activate>, mut out: MessageWriter<DeckCommand>| {
                    out.write(match kind {
                        StepButton::Less => DeckCommand::Remove(card),
                        StepButton::More => DeckCommand::Add(card),
                    });
                })
                .observe(move |click: On<PointerClick>, mut out: MessageWriter<DeckCommand>| {
                    if click.button == PointerButton::Secondary {
                        out.write(DeckCommand::Read(card));
                    }
                });
            }
        });
    }
}

/// A ribbon in a card's stack: a line of words, or a thin strip when the card is too small for words.
fn ribbon(stack: &mut ChildSpawnerCommands, kind: Ribbon, words: bool) {
    let mut node = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        flex_shrink: 0.0,
        ..default()
    };
    if words {
        node.padding = UiRect::axes(px(2), px(1));
        node.min_height = px(RIBBON);
    } else {
        node.height = px(STRIP);
    }
    let mut r = stack.spawn((kind, node, BackgroundColor(kind.fill()), Pickable::IGNORE));
    if words {
        r.with_children(|r| {
            r.spawn((style::centered(kind.words(), kind.size(), kind.ink()), Pickable::IGNORE));
        });
    }
}

/// Shows the − and + of the cards in the deck while the pointer is over the card.
pub fn show_steppers(
    forced: Option<Res<SteppersOn>>,
    cards: Query<&Hovered>,
    mut steppers: Query<(&Steppers, &mut Visibility)>,
) {
    let forced = forced.is_some_and(|f| f.0);
    for (Steppers(card), mut visibility) in &mut steppers {
        let over = forced || cards.get(*card).is_ok_and(Hovered::get);
        visibility.set_if_neq(if over { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The scrolling box the rows of the grid are laid in.
#[derive(Component)]
pub struct CardGrid;

/// The tall node inside it, as high as every row together.
#[derive(Component)]
pub struct GridContent;

#[derive(Component)]
pub struct GridRow(pub usize);

/// What the list says when it is empty.
#[derive(Component)]
pub struct EmptyNote;

/// What the grid draws, and what it has drawn.
#[derive(Resource, Default)]
pub struct GridView {
    /// The cards to draw, in order.
    pub shown: Vec<CardIdx>,
    /// How many copies of each card the deck holds, shown on the card.
    pub counts: HashMap<CardIdx, u8>,
    /// The Leader, for the cards that do nothing under it.
    pub leader: Option<CardIdx>,
    /// The deck's format, for the cards it bans.
    pub format: DeckFormat,
    /// What to say when no card is shown.
    pub empty: String,
    /// Counts up when what a drawn row shows has changed.
    pub rev: u64,
    drawn: Option<(u64, usize, u32)>,
    rows: HashMap<usize, Entity>,
    note: Option<Entity>,
    /// Rows spawned since the start, for the tests.
    pub rows_spawned: usize,
    /// The row's height as of the last layout.
    pub row_height: f32,
    pub columns: usize,
}

/// After layout: draws the rows in view, and takes the others away. A new list, new counts or a
/// new width draw every row again. A scroll draws only the rows that came into view.
pub fn sync_grid(
    mut commands: Commands,
    mut view: ResMut<GridView>,
    library: Res<crate::Library>,
    mut art: Option<ResMut<CardArt>>,
    mut grids: Query<(&ComputedNode, &mut ScrollPosition, &Children), With<CardGrid>>,
    mut contents: Query<&mut Node, With<GridContent>>,
) {
    let Ok((computed, mut scroll, children)) = grids.single_mut() else { return };
    let Some(content) = children.iter().find(|c| contents.contains(*c)) else { return };
    let size = computed.size() * computed.inverse_scale_factor;
    if size.x < 1.0 || size.y < 1.0 {
        return;
    }
    let (cols, w) = columns(size.x);
    let rh = card_h(w) + CAPTION + GAP;
    let total_rows = view.shown.len().div_ceil(cols);
    let height = (total_rows as f32 * rh - GAP).max(0.0);
    if let Ok(mut node) = contents.get_mut(content)
        && node.height != px(height)
    {
        node.height = px(height);
    }
    view.row_height = rh;
    view.columns = cols;
    let max = (height - size.y).max(0.0);
    if scroll.y > max {
        scroll.y = max;
    }
    let from = ((scroll.y / rh).floor() as usize).saturating_sub(1);
    let to = (((scroll.y + size.y) / rh).ceil() as usize + 1).min(total_rows);
    let key = (view.rev, cols, w.to_bits());
    if view.drawn != Some(key) {
        for (_, row) in view.rows.drain() {
            commands.entity(row).despawn();
        }
        if let Some(note) = view.note.take() {
            commands.entity(note).despawn();
        }
        view.drawn = Some(key);
    }
    if view.shown.is_empty() && view.note.is_none() {
        let note = commands
            .spawn((
                EmptyNote,
                Node { position_type: PositionType::Absolute, left: px(4), top: px(8), width: percent(100), ..default() },
                style::text(view.empty.clone(), style::BODY, style::MUTED),
                ChildOf(content),
            ))
            .id();
        view.note = Some(note);
    }
    let gone: Vec<usize> = view.rows.keys().copied().filter(|r| *r < from || *r >= to).collect();
    for r in gone {
        if let Some(row) = view.rows.remove(&r) {
            commands.entity(row).despawn();
        }
    }
    let db: std::sync::Arc<CardDb> = library.db.clone();
    for r in from..to {
        if view.rows.contains_key(&r) {
            continue;
        }
        let cards: Vec<CardIdx> = view.shown.iter().skip(r * cols).take(cols).copied().collect();
        let leader = view.leader.map(|l| db.def(l));
        let format = view.format;
        let row = commands
            .spawn((
                GridRow(r),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(r as f32 * rh),
                    width: percent(100),
                    height: px(rh),
                    column_gap: px(GAP),
                    ..default()
                },
                ChildOf(content),
            ))
            .with_children(|row| {
                for card in cards {
                    let def = db.def(card);
                    spawn_cell(
                        row,
                        art.as_deref_mut(),
                        &Cell {
                            def,
                            card,
                            width: w,
                            role: Role::Grid,
                            idle: leader.is_some_and(|l| idle_under(l, def)),
                            banned: banned(def, format, &db),
                            misfit: false,
                            caption: true,
                            cost: false,
                            count: view.counts.get(&card).copied().filter(|n| *n > 0),
                            words: true,
                            marked: false,
                        },
                    );
                }
            })
            .id();
        view.rows.insert(r, row);
        view.rows_spawned += 1;
    }
}

/// Gives a card its picture once the picture is there, and takes its plain face away. It looks
/// a few times a second: a picture the copy at start hasn't reached yet comes by itself.
pub fn fill_pictures(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut last: Local<f32>,
    art: Option<ResMut<CardArt>>,
    pending: Query<(Entity, &Pending, &Children, Has<FullSize>)>,
    faces: Query<(), With<PlainFace>>,
) {
    let Some(mut art) = art else { return };
    if pending.is_empty() || time.elapsed_secs() - *last < 0.4 {
        return;
    }
    *last = time.elapsed_secs();
    for (pic, Pending(id), children, full) in &pending {
        let Some(handle) = (if full { art.full(id) } else { art.grid(id) }) else { continue };
        commands.entity(pic).insert(ImageNode::new(handle)).remove::<(Pending, FullSize)>();
        for &child in children {
            if faces.contains(child) {
                commands.entity(child).despawn();
            }
        }
    }
}

/// After layout: a name wider than its box is cut with "…" until it fits on one line, and gets
/// letters back when the box grows. A cut keeps fewer characters in proportion to how far the name
/// overflows, so it ends in a few frames, and the cut is always between letters.
pub fn fit_labels(mut names: Query<(&mut Fitted, &ComputedNode, &ChildOf, &mut Text)>, parents: Query<&ComputedNode>) {
    for (mut name, node, parent, mut text) in &mut names {
        let Ok(room) = parents.get(parent.parent()) else { continue };
        let (have, room) = (node.size().x, room.size().x);
        if room <= 0.0 || have <= 0.0 {
            continue;
        }
        let total = name.full.chars().count();
        let kept = if have > room + 0.5 {
            ((name.shown as f32 * room / have) as usize).saturating_sub(1).clamp(1, name.shown.max(2) - 1)
        } else if room > name.room + 0.5 && name.shown < total {
            ((name.shown as f32 * room / have) as usize).clamp(name.shown, total)
        } else {
            name.shown
        };
        if name.room != room {
            name.room = room;
        }
        if kept == name.shown {
            continue;
        }
        name.shown = kept;
        text.0 = if kept >= total {
            name.full.clone()
        } else {
            let cut: String = name.full.chars().take(kept).collect();
            format!("{}\u{2026}", cut.trim_end())
        };
    }
}

/// The scrolling box of the grid, with its scrollbar, as a bundle of the box and its content.
pub fn grid_box() -> impl Bundle {
    (
        CardGrid,
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_height: px(0),
            min_width: px(0),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollArea,
        children![(GridContent, Node { width: percent(100), flex_shrink: 0.0, ..default() })],
    )
}
