//! The dropdown of Play vs AI: a closed button with the chosen deck's name, and an open list under
//! it. A row shows the Leader's small picture, the name and, for a deck that can't be played, why.
//! Only one list is open at a time. A click elsewhere or Esc closes it, the arrow keys move
//! through the rows that can be chosen, and Enter chooses.

use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::{Activate, Button, ScrollArea, observe};

use crate::art::CardArt;
use crate::card_grid::{self, Cell, Role, card_h};
use crate::past_games::one_line;
use crate::picks::{Entry, Pick, StartForm, offered, playable, shown_name};
use crate::style::{self, Look};
use crate::{Library, Whose};

/// The closed dropdown of one side: its button.
#[derive(Component)]
pub struct Dropdown(pub Whose);

/// The open list of one side, under its button or, where there is no room under it, over it.
#[derive(Component)]
pub struct DropdownList(pub Whose);

/// One row of an open list: `entry` is its place in `picks::offered` for the side.
#[derive(Component)]
pub struct DropdownRow {
    pub side: Whose,
    pub entry: usize,
}

/// The side whose list is open.
#[derive(Resource, Default)]
pub struct OpenDropdown(pub Option<Whose>);

/// The row the arrow keys are on, and how many more frames the list scrolls to keep it in view.
#[derive(Resource, Default)]
pub(crate) struct Cursor {
    pub entry: Option<usize>,
    pub reveal: u8,
}

/// How far the open list is scrolled, so that a redraw leaves it where it was.
#[derive(Resource, Default)]
pub(crate) struct ListScroll(pub f32);

/// The part of the open list that scrolls.
#[derive(Component)]
pub(crate) struct DropdownArea(Whose);

/// The row the keys or the choice stand on.
#[derive(Component)]
pub(crate) struct CursorRow;

/// The room a row takes, and the least height a list opens with before it opens the other way.
const ROW: f32 = 58.0;
const LEAST_ROWS: f32 = 3.0;
/// What a list leaves free at the window's edge, and between itself and its button.
const EDGE: f32 = 12.0;
const GAP: f32 = 6.0;
/// The Leader's picture in a row.
const THUMB: f32 = 36.0;

/// What one dropdown is drawn from.
pub(crate) struct DropdownView<'a> {
    pub library: &'a Library,
    pub chosen: Option<Pick>,
    pub open: bool,
    pub cursor: Option<usize>,
    pub width: f32,
    pub height: f32,
    pub scroll: f32,
}

/// Whether a row can be chosen: a deck that can be played, or Random while some deck can be.
pub(crate) fn can_choose(library: &Library, side: Whose, entry: Entry) -> bool {
    match entry {
        Entry::Deck(i) => library.decks[i].refusal.is_none(),
        Entry::Random => !playable(library, side).is_empty(),
    }
}

/// The place in the side's list of what is chosen.
pub(crate) fn place_of(library: &Library, side: Whose, chosen: Option<Pick>) -> Option<usize> {
    let chosen = chosen?;
    offered(library, side).into_iter().position(|entry| match (entry, chosen) {
        (Entry::Deck(i), Pick::Deck(j)) => i == j,
        (Entry::Random, Pick::Random) => true,
        _ => false,
    })
}

/// The button, and under it the list when it is open.
pub(crate) fn spawn(parent: &mut ChildSpawnerCommands, side: Whose, view: &DropdownView, art: Option<&mut CardArt>) {
    let library = view.library;
    let label = match view.chosen {
        Some(Pick::Deck(i)) => shown_name(&library.decks[i]),
        Some(Pick::Random) => "Random".to_owned(),
        None => "Pick a deck".to_owned(),
    };
    let ink = if view.chosen.is_some() { style::TEXT } else { style::MUTED };
    parent
        .spawn(Node { width: px(view.width), flex_direction: FlexDirection::Column, ..default() })
        .with_children(|wrap| {
            wrap.spawn((
                Dropdown(side),
                Button,
                Hovered::default(),
                Look::Plain,
                Node {
                    width: px(view.width),
                    height: px(view.height),
                    padding: UiRect::axes(px(16), px(0)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(6)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    ..default()
                },
                BorderColor::all(if view.open { style::MINE_EDGE } else { style::MUTED }),
                BackgroundColor(style::BUTTON),
                observe(move |_: On<Activate>, mut open: ResMut<OpenDropdown>, mut cursor: ResMut<Cursor>, mut scroll: ResMut<ListScroll>| {
                    open.0 = if open.0 == Some(side) { None } else { Some(side) };
                    *cursor = Cursor { entry: None, reveal: 8 };
                    scroll.0 = 0.0;
                }),
            ))
            .with_children(|button| {
                button.spawn((
                    Node { flex_shrink: 1.0, min_width: px(0), overflow: Overflow::clip(), ..default() },
                    Pickable::IGNORE,
                    children![(style::text(label, style::BODY + 2.0, ink), TextLayout::no_wrap(), Pickable::IGNORE)],
                ));
                // The caret: a square turned a quarter, with two sides drawn.
                button.spawn((
                    Node {
                        width: px(9),
                        height: px(9),
                        flex_shrink: 0.0,
                        border: UiRect { right: px(2), bottom: px(2), ..default() },
                        margin: UiRect::bottom(px(if view.open { -3 } else { 3 })),
                        ..default()
                    },
                    UiTransform::from_rotation(Rot2::degrees(if view.open { -135.0 } else { 45.0 })),
                    BorderColor::all(style::TEXT),
                    Pickable::IGNORE,
                ));
            });
            if view.open {
                list(wrap, side, view, art);
            }
        });
}

fn list(wrap: &mut ChildSpawnerCommands, side: Whose, view: &DropdownView, mut art: Option<&mut CardArt>) {
    let library = view.library;
    wrap.spawn((
        DropdownList(side),
        Node {
            position_type: PositionType::Absolute,
            top: percent(100),
            left: px(0),
            width: percent(100),
            margin: UiRect::top(px(GAP)),
            max_height: px(ROW * 12.0),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            column_gap: px(4),
            min_height: px(0),
            ..default()
        },
        GlobalZIndex(30),
        BackgroundColor(style::MENU),
        BorderColor::all(style::MUTED),
    ))
    .with_children(|list| {
        let area = list
            .spawn((
                DropdownArea(side),
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: px(0),
                    min_height: px(0),
                    row_gap: px(2),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition(Vec2::new(0.0, view.scroll)),
                ScrollArea,
            ))
            .with_children(|rows| {
                for (at, entry) in offered(library, side).into_iter().enumerate() {
                    let here = view.cursor == Some(at);
                    match entry {
                        Entry::Deck(i) => deck_row(rows, library, side, at, i, view.chosen == Some(Pick::Deck(i)), here, art.as_deref_mut()),
                        Entry::Random => random_row(rows, library, side, at, view.chosen == Some(Pick::Random), here),
                    }
                }
            })
            .id();
        list.spawn(crate::panel::scrollbar(area));
    });
}

fn row_node() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(12),
        padding: UiRect::axes(px(10), px(6)),
        min_height: px(ROW - 2.0),
        flex_shrink: 0.0,
        border_radius: BorderRadius::all(px(6)),
        ..default()
    }
}

/// A row: a button that chooses its entry when it can be chosen, else a plain greyed one.
fn row_of<'a>(rows: &'a mut ChildSpawnerCommands, side: Whose, at: usize, enabled: bool, chosen: bool, here: bool) -> EntityCommands<'a> {
    let mut row = rows.spawn((DropdownRow { side, entry: at }, row_node()));
    if here {
        row.insert((CursorRow, Outline::new(px(2), px(-2), style::MINE_EDGE)));
    }
    if enabled {
        row.insert((
            Button,
            Hovered::default(),
            if chosen { Look::Chosen } else { Look::Plain },
            BackgroundColor(style::BUTTON),
            observe(move |_: On<Activate>, library: Res<Library>, mut form: ResMut<StartForm>, mut open: ResMut<OpenDropdown>| {
                choose(&library, &mut form, side, at);
                open.0 = None;
            }),
        ));
    } else {
        row.insert(BackgroundColor(style::CENTER));
    }
    row
}

/// Chooses the entry `at` of `side`'s list, when it can be chosen.
pub(crate) fn choose(library: &Library, form: &mut StartForm, side: Whose, at: usize) -> bool {
    let Some(&entry) = offered(library, side).get(at) else { return false };
    if !can_choose(library, side, entry) {
        return false;
    }
    match entry {
        Entry::Deck(i) => form.choose(side, Pick::Deck(i)),
        Entry::Random => form.choose(side, Pick::Random),
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn deck_row(
    rows: &mut ChildSpawnerCommands,
    library: &Library,
    side: Whose,
    at: usize,
    i: usize,
    chosen: bool,
    here: bool,
    art: Option<&mut CardArt>,
) {
    let deck = &library.decks[i];
    let db = &library.db;
    let leader = deck.list.leader.as_deref().and_then(|id| db.idx(id));
    row_of(rows, side, at, deck.refusal.is_none(), chosen, here).with_children(|row| {
        match leader {
            Some(card) => card_grid::spawn_cell(
                row,
                art,
                &Cell {
                    def: db.def(card),
                    card,
                    width: THUMB,
                    role: Role::Thumb,
                    idle: false,
                    banned: false,
                    misfit: false,
                    caption: false,
                    cost: false,
                    count: None,
                    words: false,
                    marked: false,
                },
            ),
            None => {
                row.spawn((
                    Node {
                        width: px(THUMB),
                        height: px(card_h(THUMB)),
                        flex_shrink: 0.0,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BorderColor::all(style::MUTED),
                ));
            }
        }
        row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), min_width: px(0), row_gap: px(2), ..default() })
            .with_children(|text| {
                let ink = if deck.refusal.is_none() { style::TEXT } else { style::MUTED };
                text.spawn((
                    Node { overflow: Overflow::clip(), ..default() },
                    Pickable::IGNORE,
                    children![(style::text(shown_name(deck), style::BODY, ink), TextLayout::no_wrap(), Pickable::IGNORE)],
                ));
                if let Some(why) = &deck.refusal {
                    text.spawn((style::text(one_line(why), style::SMALL, style::WARNING), Pickable::IGNORE));
                }
            });
    });
}

fn random_row(rows: &mut ChildSpawnerCommands, library: &Library, side: Whose, at: usize, chosen: bool, here: bool) {
    let n = playable(library, side).len();
    row_of(rows, side, at, n > 0, chosen, here).with_children(|row| {
        card_back(row, THUMB, 14.0);
        row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() }).with_children(|text| {
            text.spawn((style::text("Random", style::BODY, if n > 0 { style::TEXT } else { style::MUTED }), Pickable::IGNORE));
            let words = match n {
                0 => "No deck can be played.".to_owned(),
                1 => "The one deck that can be played.".to_owned(),
                n => format!("One of the {n} decks that can be played."),
            };
            text.spawn((style::text(words, style::SMALL, style::MUTED), Pickable::IGNORE));
        });
    });
}

/// A card's back with a "?", `width` points across.
pub(crate) fn card_back(parent: &mut ChildSpawnerCommands, width: f32, mark: f32) {
    parent.spawn((
        Node {
            width: px(width),
            height: px(card_h(width)),
            flex_shrink: 0.0,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(if width > 70.0 { 8 } else { 3 })),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(style::MUTED),
        BackgroundColor(style::CARD_BACK),
        Pickable::IGNORE,
        children![(style::text("?", mark, style::TEXT), Pickable::IGNORE)],
    ));
}

/// A dropdown's button or its list.
type InADropdown = Or<(With<Dropdown>, With<DropdownList>)>;

/// A click on anything that isn't a dropdown or its list closes the open one. A click on a
/// dropdown's button or a row is theirs.
pub(crate) fn close_on_click_elsewhere(
    mut clicks: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    inside: Query<(), InADropdown>,
    mut open: ResMut<OpenDropdown>,
) {
    for click in clicks.read() {
        if click.button == PointerButton::Primary
            && open.0.is_some()
            && !std::iter::once(click.entity).chain(parents.iter_ancestors(click.entity)).any(|e| inside.contains(e))
        {
            open.0 = None;
        }
    }
}

/// The arrow keys move the cursor through the rows that can be chosen, skipping greyed rows and
/// headings, and Enter chooses the one it stands on.
pub(crate) fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    library: Res<Library>,
    mut form: ResMut<StartForm>,
    mut open: ResMut<OpenDropdown>,
    mut cursor: ResMut<Cursor>,
) {
    let Some(side) = open.0 else { return };
    let rows = offered(&library, side);
    let ok = |at: &usize| can_choose(&library, side, rows[*at]);
    let step = |from: Option<usize>, down: bool| -> Option<usize> {
        let n = rows.len();
        let start = match (from, down) {
            (Some(at), true) => at + 1,
            (Some(at), false) => at.checked_sub(1)?,
            (None, true) => 0,
            (None, false) => n.checked_sub(1)?,
        };
        if down { (start..n).find(ok) } else { (0..=start).rev().find(ok) }
    };
    if keys.just_pressed(KeyCode::ArrowDown) {
        let to = step(cursor.entry, true).or(cursor.entry);
        *cursor = Cursor { entry: to, reveal: 4 };
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        let to = step(cursor.entry, false).or(cursor.entry);
        *cursor = Cursor { entry: to, reveal: 4 };
    }
    if keys.just_pressed(KeyCode::Enter)
        && let Some(at) = cursor.entry
        && choose(&library, &mut form, side, at)
    {
        open.0 = None;
    }
}

/// While a list is open and the cursor has not been moved, it stands on the chosen deck.
pub(crate) fn settle_cursor(library: Res<Library>, form: Res<StartForm>, open: Res<OpenDropdown>, mut cursor: ResMut<Cursor>) {
    let Some(side) = open.0 else { return };
    if cursor.entry.is_none() {
        let at = place_of(&library, side, form.pick(side)).or_else(|| {
            let rows = offered(&library, side);
            (0..rows.len()).find(|&at| can_choose(&library, side, rows[at]))
        });
        if at.is_some() {
            cursor.entry = at;
        }
    }
}

/// Keeps the open list's scroll, to give the next drawing of it.
pub(crate) fn remember_scroll(areas: Query<&ScrollPosition, With<DropdownArea>>, mut scroll: ResMut<ListScroll>, cursor: Res<Cursor>) {
    if cursor.reveal > 0 {
        return;
    }
    if let Ok(at) = areas.single()
        && (scroll.0 - at.y).abs() > 0.5
    {
        scroll.0 = at.y;
    }
}

/// Scrolls the open list so that its cursor row is in view, for a few frames after it opens or the
/// cursor moves, while the list's room settles.
pub(crate) fn reveal(
    mut cursor: ResMut<Cursor>,
    mut scroll: ResMut<ListScroll>,
    mut areas: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition), With<DropdownArea>>,
    rows: Query<(&ComputedNode, &UiGlobalTransform), With<CursorRow>>,
) {
    if cursor.reveal == 0 {
        return;
    }
    cursor.reveal -= 1;
    let (Ok((area, area_at, mut at)), Ok((row, row_at))) = (areas.single_mut(), rows.single()) else { return };
    if area.size().y <= 0.0 || row.size().y <= 0.0 {
        return;
    }
    let k = area.inverse_scale_factor;
    let (view, height) = (area.size().y * k, row.size().y * k);
    let top = (row_at.translation.y - row.size().y / 2.0 - (area_at.translation.y - area.size().y / 2.0)) * k + at.y;
    let want = if top < at.y {
        top - 4.0
    } else if top + height > at.y + view {
        top + height - view + 4.0
    } else {
        at.y
    };
    if (want - at.y).abs() > 0.5 {
        at.y = want.max(0.0);
    }
    scroll.0 = at.y;
}

/// Where a list goes and how tall it may be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Room {
    /// Over its button's top instead of under its foot.
    pub up: bool,
    pub height: f32,
}

/// The room for a list of `need` points whose button spans `top` to `bottom` in a window `window`
/// points tall: under the button, or over it when under it is less than a few rows and over it
/// is more. A list always has at least one row.
pub(crate) fn room_for(window: f32, top: f32, bottom: f32, need: f32) -> Room {
    let below = window - bottom - EDGE - GAP;
    let above = top - EDGE - GAP;
    let least = (ROW * LEAST_ROWS).min(need);
    let up = below < least && above > below;
    Room { up, height: if up { above } else { below }.max(ROW) }
}

/// After layout: gives each open list the room between its button and the window's edge, and opens
/// it over the button's top instead when there is more room there and under the button is too
/// little for a few rows. The list never covers its own button and never leaves the window.
pub(crate) fn fit_lists(
    cameras: Query<&Camera>,
    mut lists: Query<(&DropdownList, &ChildOf, &mut Node)>,
    wrappers: Query<(&ComputedNode, &UiGlobalTransform), Without<DropdownList>>,
    areas: Query<(&DropdownArea, &ComputedNode)>,
) {
    let window = cameras.iter().find_map(Camera::logical_target_size).unwrap_or(Vec2::new(1280.0, 800.0));
    for (DropdownList(side), parent, mut node) in &mut lists {
        let Ok((wrap, at)) = wrappers.get(parent.parent()) else { continue };
        let k = wrap.inverse_scale_factor;
        let (top, bottom) = ((at.translation.y - wrap.size().y / 2.0) * k, (at.translation.y + wrap.size().y / 2.0) * k);
        let need = areas.iter().find(|(a, _)| a.0 == *side).map_or(ROW * 5.0, |(_, a)| a.content_size().y * a.inverse_scale_factor + 14.0);
        let Room { up, height } = room_for(window.y, top, bottom, need);
        let (max_height, top_val, bottom_val) = if up { (px(height), Val::Auto, percent(100)) } else { (px(height), percent(100), Val::Auto) };
        let margin = if up { UiRect::bottom(px(GAP)) } else { UiRect::top(px(GAP)) };
        if node.max_height != max_height || node.top != top_val || node.bottom != bottom_val || node.margin != margin {
            node.max_height = max_height;
            node.top = top_val;
            node.bottom = bottom_val;
            node.margin = margin;
        }
    }
}

/// A Leader's small picture in a row only shows the card: it takes no click, so a click on it is
/// the row's. Its right click still reads the card.
pub(crate) fn plain_thumbs(mut commands: Commands, thumbs: Query<Entity, (With<card_grid::ThumbCard>, With<Button>)>) {
    for thumb in &thumbs {
        commands.entity(thumb).remove::<Button>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_opens_under_its_button_when_there_is_room() {
        let room = room_for(800.0, 400.0, 450.0, 600.0);
        assert_eq!((room.up, room.height), (false, 800.0 - 450.0 - EDGE - GAP));
    }

    #[test]
    fn a_list_opens_over_its_button_when_under_it_is_too_little_and_over_it_is_more() {
        let room = room_for(800.0, 600.0, 650.0, 600.0);
        assert_eq!((room.up, room.height), (true, 600.0 - EDGE - GAP));
        // Over it is no better: it stays under, with at least a row.
        let room = room_for(800.0, 100.0, 700.0, 600.0);
        assert!(!room.up && room.height >= ROW);
    }

    #[test]
    fn a_short_list_needs_little_room() {
        // Two rows are 116 points of need: 120 under the button is enough.
        let room = room_for(800.0, 500.0, 640.0, 116.0);
        assert!(!room.up, "{room:?}");
    }
}
