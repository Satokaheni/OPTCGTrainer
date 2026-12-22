//! The app's colors, text sizes and button look, in one place.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

/// The table: a dark navy.
pub const BACKGROUND: Color = Color::srgb(0.04, 0.06, 0.12);
pub const PANEL: Color = Color::srgb(0.16, 0.17, 0.20);
pub const TEXT: Color = Color::srgb(0.92, 0.92, 0.90);
pub const MUTED: Color = Color::srgb(0.50, 0.51, 0.54);
pub const WARNING: Color = Color::srgb(0.95, 0.62, 0.35);
pub const BUTTON: Color = Color::srgb(0.24, 0.26, 0.30);
pub const BUTTON_HOVER: Color = Color::srgb(0.32, 0.35, 0.40);
pub const BUTTON_PRESSED: Color = Color::srgb(0.40, 0.44, 0.50);
pub const CHOSEN: Color = Color::srgb(0.20, 0.42, 0.66);
pub const CHOSEN_HOVER: Color = Color::srgb(0.26, 0.50, 0.76);
pub const CENTER: Color = Color::srgb(0.14, 0.15, 0.17);
pub const CARD_FACE: Color = Color::srgb(0.20, 0.21, 0.24);
pub const CARD_BACK: Color = Color::srgb(0.30, 0.18, 0.16);
pub const DIMMED: Color = Color::srgb(0.55, 0.55, 0.55);
/// Over a card I can't take: the prompt's background (`CENTER`) at 55%, so the card shows through
/// at about 45% (ruling R54).
pub const FADE: Color = Color::srgba(0.14, 0.15, 0.17, 0.55);
pub const BARRIER: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
/// Outlines: a box with an option, the selected box, and the box the pointed-at option names.
pub const ACTIONABLE: Color = Color::srgb(0.42, 0.86, 0.50);
pub const SELECTED: Color = Color::srgb(1.0, 0.80, 0.28);
pub const POINTED: Color = Color::srgb(0.35, 0.82, 1.0);
/// The outline of a card selected for a step that picks several cards (ruling R39).
pub const PICKED: Color = Color::srgb(0.98, 0.42, 0.82);
pub const CHIP: Color = Color::srgba(0.04, 0.04, 0.06, 0.85);
/// The two playmats, dark tints of blue (mine) and red (the bot's), and the brighter tints of their
/// edges and glows.
pub const MAT_MINE: Color = Color::srgb(0.07, 0.12, 0.25);
pub const MAT_BOTS: Color = Color::srgb(0.24, 0.08, 0.11);
pub const MINE_EDGE: Color = Color::srgb(0.29, 0.51, 0.93);
pub const BOTS_EDGE: Color = Color::srgb(0.90, 0.32, 0.38);
/// Status symbols: can't attack, can't be rested, effects negated, [Blocker].
pub const CANT_ATTACK: Color = Color::srgb(0.86, 0.20, 0.20);
pub const CANT_REST: Color = Color::srgb(0.88, 0.52, 0.10);
pub const NEGATED: Color = Color::srgb(0.55, 0.30, 0.78);
pub const BLOCKER: Color = Color::srgb(0.16, 0.48, 0.86);
pub const MENU: Color = Color::srgb(0.20, 0.21, 0.25);
pub const DON: Color = Color::srgb(0.94, 0.78, 0.34);
pub const INK: Color = Color::srgb(0.08, 0.07, 0.05);
/// Log markers: my lines, the bot's lines, flags; turn separators.
pub const MINE: Color = Color::srgb(0.42, 0.68, 1.0);
pub const BOTS: Color = Color::srgb(0.96, 0.52, 0.38);
pub const FLAG: Color = Color::srgb(1.0, 0.88, 0.30);
pub const TURN: Color = Color::srgb(0.80, 0.82, 0.86);

/// System fonts that carry `−` and `•`, which card text uses.
pub const FONT_FAMILIES: &str = "Helvetica Neue, Helvetica, Arial";

pub const TITLE: f32 = 28.0;
pub const HEADING: f32 = 19.0;
pub const BODY: f32 = 16.0;
pub const SMALL: f32 = 13.0;
pub const TINY: f32 = 11.5;

/// A length that grows with the window's height: `n` points at the 800-point minimum. Cards and
/// the mats are sized this way, so a taller window draws bigger cards.
pub fn tall(n: f32) -> Val {
    Val::Vh(n / 8.0)
}

pub fn font(size: f32) -> TextFont {
    TextFont {
        font: FontSource::families(FONT_FAMILIES),
        font_size: FontSize::Px(size),
        ..default()
    }
}

pub fn text(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(text), font(size), TextColor(color))
}

/// `text` whose lines are each centered, when it wraps.
pub fn centered(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        font(size),
        TextColor(color),
        TextLayout::justify(Justify::Center),
    )
}

/// Whether a button shows the current pick among its row.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Plain,
    Chosen,
}

/// A card color's stripe.
pub fn card_color(name: &str) -> Color {
    match name {
        "Red" => Color::srgb(0.80, 0.22, 0.22),
        "Green" => Color::srgb(0.20, 0.62, 0.36),
        "Blue" => Color::srgb(0.22, 0.45, 0.85),
        "Purple" => Color::srgb(0.56, 0.32, 0.74),
        "Black" => Color::srgb(0.10, 0.10, 0.11),
        "Yellow" => Color::srgb(0.92, 0.80, 0.24),
        _ => MUTED,
    }
}

/// A button with one text label. Attach an `observe(|_: On<Activate>| ..)` for its action.
pub fn button(label: impl Into<String>, look: Look) -> impl Bundle {
    sized_button(label, look, BODY, (14.0, 7.0))
}

/// A smaller button, for the tools menu and the options.
pub fn small_button(label: impl Into<String>, look: Look) -> impl Bundle {
    sized_button(label, look, SMALL, (8.0, 4.0))
}

fn sized_button(label: impl Into<String>, look: Look, size: f32, pad: (f32, f32)) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        look,
        // A label too long for where the button sits wraps, in a narrow margin or the banner.
        Node {
            max_width: percent(100),
            padding: UiRect::axes(px(pad.0), px(pad.1)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(MUTED),
        BackgroundColor(fill(look, false, false)),
        children![centered(label, size, TEXT)],
    )
}

fn fill(look: Look, hovered: bool, pressed: bool) -> Color {
    match (look, hovered, pressed) {
        (_, _, true) => BUTTON_PRESSED,
        (Look::Chosen, true, _) => CHOSEN_HOVER,
        (Look::Chosen, false, _) => CHOSEN,
        (Look::Plain, true, _) => BUTTON_HOVER,
        (Look::Plain, false, _) => BUTTON,
    }
}

pub fn paint_buttons(
    mut buttons: Query<(&Look, &Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (look, hovered, pressed, mut color) in &mut buttons {
        color.set_if_neq(BackgroundColor(fill(*look, hovered.get(), pressed)));
    }
}
