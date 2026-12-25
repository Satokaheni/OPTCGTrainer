//! Adapted from Bevy 0.20.1, `crates/bevy_ui_widgets/src/button.rs`
//! (https://github.com/bevyengine/bevy), which is MIT OR Apache-2.0; it is used here under MIT.
//! The MIT permission notice, as shipped in Bevy's package, is in `LICENSE-BEVY-MIT`, next to this
//! crate's `Cargo.toml`. Changes: the pointer handlers act only for the primary button, and
//! `ActivateOnPress` is removed.
//!
//! Bevy's `Button` acts on a press of any mouse button: a right click on End turn ends the turn.
//! On the board only a left click acts, so this plugin stands in for Bevy's `ButtonPlugin`: the
//! same observers, with the pointer ones ignoring every button but the primary one. Every
//! `Button` in the app then looks pressed and sends `Activate` for a left click alone, and still
//! for Enter or Space on a focused button.
//!
//! `BoardPlugin` adds it, and the real window's `DefaultPlugins` has Bevy's `ButtonPlugin` taken
//! out (`lib.rs`), so the two never run together. Bevy's `ActivateOnPress` is left out: nothing
//! here uses it.

use bevy::input::ButtonState;
use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::input_focus::FocusedInput;
use bevy::picking::events::{PointerClick, PointerDragEnd, PointerPress, PointerRelease};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::{InteractionDisabled, Pressed};
use bevy::ui_widgets::{Activate, Button};

pub struct PrimaryButtonPlugin;

impl Plugin for PrimaryButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(on_key)
            .add_observer(on_press)
            .add_observer(on_release)
            .add_observer(on_click)
            .add_observer(on_drag_end)
            .add_observer(on_cancel);
    }
}

fn on_key(
    mut event: On<FocusedInput<KeyboardInput>>,
    buttons: Query<Has<InteractionDisabled>, With<Button>>,
    mut commands: Commands,
) {
    if let Ok(disabled) = buttons.get(event.focused_entity)
        && !disabled
    {
        let input = &event.input;
        if !input.repeat
            && input.state == ButtonState::Pressed
            && (input.key_code == KeyCode::Enter || input.key_code == KeyCode::Space)
        {
            event.propagate(false);
            commands.trigger(Activate {
                entity: event.focused_entity,
            });
        }
    }
}

/// A press of any button on a button stops there; only the primary one presses it.
fn on_press(
    mut press: On<PointerPress>,
    buttons: Query<(Has<InteractionDisabled>, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    let entity = press.entity;
    if let Ok((disabled, pressed)) = buttons.get(entity) {
        press.propagate(false);
        if press.button == PointerButton::Primary && !disabled && !pressed {
            commands.entity(entity).insert(Pressed);
        }
    }
}

fn on_release(
    mut release: On<PointerRelease>,
    buttons: Query<(Has<InteractionDisabled>, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    let entity = release.entity;
    if let Ok((disabled, pressed)) = buttons.get(entity) {
        release.propagate(false);
        if release.button == PointerButton::Primary && !disabled && pressed {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}

/// A click of any button on a button stops there, so a right click on a card inside one doesn't
/// reach the button under it; only a primary click that follows a primary press activates it.
fn on_click(
    mut click: On<PointerClick>,
    buttons: Query<(Has<Pressed>, Has<InteractionDisabled>), With<Button>>,
    mut commands: Commands,
) {
    let entity = click.entity;
    if let Ok((pressed, disabled)) = buttons.get(entity) {
        click.propagate(false);
        if click.button == PointerButton::Primary && pressed && !disabled {
            commands.trigger(Activate { entity });
        }
    }
}

fn on_drag_end(
    mut end: On<PointerDragEnd>,
    buttons: Query<(Has<InteractionDisabled>, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    let entity = end.entity;
    if let Ok((disabled, pressed)) = buttons.get(entity) {
        end.propagate(false);
        if end.button == PointerButton::Primary && !disabled && pressed {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}

fn on_cancel(
    mut cancel: On<bevy::picking::events::PointerCancel>,
    buttons: Query<(Has<InteractionDisabled>, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    let entity = cancel.entity;
    if let Ok((disabled, pressed)) = buttons.get(entity) {
        cancel.propagate(false);
        if !disabled && pressed {
            commands.entity(entity).remove::<Pressed>();
        }
    }
}
