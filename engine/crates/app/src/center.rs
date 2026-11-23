//! The prompt (ruling R52), in the middle of the left column between the bot's hand and mine,
//! only as tall as its content (ruling R29), with each of its lines centered (ruling R33): the
//! effect step being answered, or the status line, with the buttons that name no card under it;
//! the bot's turn to decide; the battle line; and the game-over banner. Under the lines, the cards
//! of the moment (`choices`): the card resolving, either seat's, and while I decide the cards I
//! choose from or put back. Then show-everything's hidden lists, and End turn last, right over my
//! hand. When the prompt needs more room than the column has, its cards scroll.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea, observe};
use optcg_play::board::{CardBox, Hidden};
use optcg_play::session::Waiting;

use crate::UiCommand;
use crate::board_ui::Draw;
use crate::buttons::{end_turn_button, option_button, send_picks_button};
use crate::driver::BotSpeed;
use crate::style::{self, Look, tall};

/// The buttons right under the status line: the options that name no card, End turn aside, any
/// option whose card isn't drawn, and the button that sends the cards selected for a step that
/// picks several.
#[derive(Component)]
pub struct PromptButtons;

/// The most and the least show-everything's lists take, in points at the 800-point minimum. They
/// scroll, and give way to the cards when the column is short.
const LIST_HEIGHT: f32 = 110.0;
const LEAST_LIST: f32 = 40.0;

/// The prompt's panel, in the middle of the left column.
#[derive(Component)]
pub struct CenterPrompt;

/// The prompt's lines, each centered in it.
#[derive(Component)]
pub struct PromptLines;

/// The line saying what the effect step I'm answering does.
#[derive(Component)]
pub struct StepText;

pub(crate) fn center(l: &mut ChildSpawnerCommands, d: &mut Draw) {
    // The room between the hands. The prompt sits in its middle, and gives way when it is short.
    l.spawn(Node {
        flex_grow: 1.0,
        flex_basis: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        ..default()
    })
    .with_children(|room| {
        // Its parts span its width, so their wrapped lines are measured at the width they take.
        room.spawn((
            CenterPrompt,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                flex_shrink: 1.0,
                min_height: px(0),
                // A word too long for the column is cut at its edge.
                overflow: Overflow {
                    x: OverflowAxis::Clip,
                    y: OverflowAxis::Visible,
                },
                padding: UiRect::axes(px(5), px(6)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(style::CENTER),
            Outline::new(px(1), px(0), style::BUTTON),
            // Under the card menus.
            GlobalZIndex(3),
        ))
        .with_children(|p| {
            lines(p, d);
            crate::choices::choices(p, d);
            if let Some(hidden) = &d.board.hidden {
                hidden_cards(p, hidden);
            }
            if let Some(o) = d.buttons.end_turn.take() {
                p.spawn(Node {
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|b| end_turn_button(b, d.buttons.serial, &o));
            }
        });
    });
}

/// A centered line of the prompt.
fn line(p: &mut ChildSpawnerCommands, text: impl Into<String>, color: Color) {
    p.spawn(style::centered(text, style::SMALL, color));
}

/// The game-over banner; or the effect step I'm answering, with the card's text when the step
/// can't be put in words, or else the status line; then the buttons that name no card with the
/// hint, or the bot's turn; then the battle.
fn lines(c: &mut ChildSpawnerCommands, d: &mut Draw) {
    let board = d.board;
    let play = d.play;
    let waiting = play.session.waiting();
    let mut column = c.spawn((
        PromptLines,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            flex_shrink: 0.0,
            ..default()
        },
    ));
    if let Waiting::Over(result) = &waiting {
        column.with_children(|p| game_over(p, result));
        return;
    }
    let buttons = match waiting {
        Waiting::Me => std::mem::take(&mut d.buttons.prompt),
        _ => Vec::new(),
    };
    let picks = d.picks.as_ref().filter(|_| waiting == Waiting::Me);
    let hint = match picks {
        Some(p) if p.selected.len() >= p.many.most => Some(format!(
            "{} selected, the most this effect takes. Click a selected card to unselect it.",
            p.selected.len()
        )),
        Some(_) => Some("Click a card with a green outline to select it.".to_owned()),
        None if waiting == Waiting::Me && !d.buttons.menu.is_empty() => {
            Some("Click a card with a green outline for its moves.".to_owned())
        }
        None => None,
    };
    let serial = d.buttons.serial;
    column.with_children(|p| {
        match &board.step {
            Some(step) => {
                p.spawn((
                    StepText,
                    style::centered(step.text.clone(), style::SMALL, style::TEXT),
                ));
                if let Some(text) = &step.effect_text {
                    line(p, text.clone(), style::MUTED);
                }
            }
            None => line(p, board.status.clone(), style::TEXT),
        }
        let bots = matches!(waiting, Waiting::Bot);
        if !buttons.is_empty() || picks.is_some() || hint.is_some() || bots {
            // One over the other in the narrow column, each as wide as the column.
            let stacked = || Node {
                align_self: AlignSelf::Stretch,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                ..default()
            };
            p.spawn(stacked()).with_children(|row| {
                if !buttons.is_empty() || picks.is_some() {
                    row.spawn((PromptButtons, stacked())).with_children(|b| {
                        if let Some(picks) = picks {
                            send_picks_button(b, serial, picks);
                        }
                        for o in &buttons {
                            option_button(b, serial, o);
                        }
                    });
                }
                if let Some(hint) = hint {
                    line(row, hint, style::MUTED);
                }
                if bots {
                    line(row, "The bot is deciding…", style::TEXT);
                    if play.speed == BotSpeed::Step {
                        row.spawn((
                            style::small_button("Next bot move", Look::Chosen),
                            observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                                out.write(UiCommand::NextBotMove);
                            }),
                        ));
                    }
                }
            });
        }
        if let Some(battle) = &board.battle {
            line(p, battle.text.clone(), style::TEXT);
        }
    });
}

pub(crate) fn names(cards: &[CardBox]) -> String {
    if cards.is_empty() {
        return "none".to_owned();
    }
    cards
        .iter()
        .map(|b| b.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Show-everything's lists, as names, top first. They scroll on their own.
fn hidden_cards(c: &mut ChildSpawnerCommands, hidden: &Hidden) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_self: AlignSelf::Stretch,
            row_gap: px(2),
            flex_shrink: 1.0,
            min_height: tall(LEAST_LIST),
            max_height: tall(LIST_HEIGHT),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollArea,
    ))
    .with_children(|h| {
        h.spawn(style::text("Hidden cards", style::BODY, style::TEXT));
        for (title, cards) in [
            ("Your deck", &hidden.my_deck),
            ("Your Life", &hidden.my_life),
            ("The bot's deck", &hidden.opp_deck),
            ("The bot's Life", &hidden.opp_life),
        ] {
            h.spawn(Node::default()).with_children(|l| {
                l.spawn(style::text(
                    format!("{title} ({}, top first): {}", cards.len(), names(cards)),
                    style::TINY,
                    style::MUTED,
                ));
            });
        }
    });
}

/// The result and the two ways on, one over the other in the narrow column.
fn game_over(c: &mut ChildSpawnerCommands, result: &str) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            align_self: AlignSelf::Stretch,
            padding: UiRect::axes(px(8), px(8)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(6)),
            flex_shrink: 0.0,
            ..default()
        },
        BorderColor::all(style::SELECTED),
        BackgroundColor(style::PANEL),
    ))
    .with_children(|b| {
        b.spawn(style::centered(
            result.to_owned(),
            style::HEADING,
            style::TEXT,
        ));
        b.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: px(6),
            max_width: percent(100),
            ..default()
        })
        .with_children(|r| {
            r.spawn((
                style::button("Play again (same decks, new seed)", Look::Chosen),
                observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::Rematch);
                }),
            ));
            r.spawn((
                style::button("Back to start", Look::Plain),
                observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::BackToStart);
                }),
            ));
        });
    });
}
