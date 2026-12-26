//! The question, at the top of the right part's panel and always in the same place: what is asked
//! now and how many are left, then the cards an effect only shows me, small, then the buttons that
//! belong to no card. In a battle it also says the two powers. A warning like "Not saved" stands
//! here too. At the end of the game it holds the result, **Play again** and **Back to start**.
//!
//! It has a fixed height, so nothing under it moves while the words and the buttons change; what
//! doesn't fit scrolls inside it, with its buttons in reach. While the pop-up window is up it
//! keeps its words and has none of the moment's buttons: they are in the window.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea, observe};
use optcg_core::Phase;
use optcg_play::board::CardBox;
use optcg_play::session::Waiting;

use crate::UiCommand;
use crate::board_ui::Draw;
use crate::buttons::{option_button, send_picks_button};
use crate::card::{Click, Size, card};
use crate::driver::BotSpeed;
use crate::panel::{scrollbar, scrollbar_giving_room_back};
use crate::style::{self, Look};

/// The buttons in the question: the options that name no card, End turn aside, any option whose
/// card isn't drawn, the button that sends the cards selected for a step that picks several, the
/// AI's **Next AI move** and the game-over buttons.
#[derive(Component)]
pub struct PromptButtons;

/// The question, at the top of the panel.
#[derive(Component)]
pub struct Banner;

/// A small card in the question: the card resolving, or one of a reveal's or a [Trigger]'s cards.
#[derive(Component)]
pub struct BannerCard;

/// The question's words.
#[derive(Component)]
pub struct PromptLines;

/// The line saying what the effect step I'm answering does.
#[derive(Component)]
pub struct StepText;

/// The scroll area that holds the question's words, cards and buttons.
#[derive(Component)]
pub struct BannerScroll;

/// The "Not saved" warning, while the last save failed.
#[derive(Component)]
pub struct NotSavedChip;

/// The words of the warning before an Event that would do nothing.
#[derive(Component)]
pub struct WarningText;

/// **Play it anyway**, in the question, while the warning stands.
#[derive(Component)]
pub struct PlayAnywayButton;

/// **Don't play**, in the question, while the warning stands.
#[derive(Component)]
pub struct DontPlayButton;

/// The question's height, in points at 1280×800, grown by the row scale.
pub(crate) const HEIGHT: f32 = 104.0;
/// The room between the question's cards, in points at 1280×800.
const CARD_GAP: f32 = 4.0;

/// The question, in the panel.
pub(crate) fn question(panel: &mut ChildSpawnerCommands, d: &mut Draw) {
    panel
        .spawn((
            Banner,
            Node {
                height: d.row(HEIGHT),
                flex_shrink: 0.0,
                padding: UiRect::axes(px(8), px(4)),
                // What reaches past it scrolls inside it and is cut at its edge.
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(6)),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            },
            BackgroundColor(style::CENTER),
            Outline::new(px(1), px(0), style::BUTTON),
        ))
        .with_children(|b| {
            // The words and the cards scroll; the buttons under them stay in reach.
            b.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                column_gap: px(4),
                ..default()
            })
            .with_children(|top| {
                let scroll = top
                    .spawn((
                        BannerScroll,
                        ScrollArea,
                        Node {
                            flex_grow: 1.0,
                            min_width: px(0),
                            min_height: px(0),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(4),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .with_children(|s| {
                        warning(s, d);
                        words(s, d);
                        cards(s, d);
                    })
                    .id();
                top.spawn(scrollbar(scroll));
            });
            buttons(b, d);
        });
}

/// The boxes the question shows: the cards an effect only shows me, while I decide and no window
/// holds them. The card resolving is in the panel.
fn shown_cards(d: &Draw) -> Vec<CardBox> {
    let board = d.board;
    if matches!(d.play.session.waiting(), Waiting::Over(_)) {
        return Vec::new();
    }
    board
        .tray
        .iter()
        .filter(|_| board.my_decision && crate::popup::shown(board).is_none())
        .flat_map(|t| t.cards.iter())
        .cloned()
        .collect()
}

/// "Not saved" and why, at the question's top.
fn warning(s: &mut ChildSpawnerCommands, d: &Draw) {
    let Some(problem) = d.save_problem else { return };
    s.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(2),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|w| {
        w.spawn((
            NotSavedChip,
            Node {
                padding: UiRect::axes(px(8), px(2)),
                border_radius: BorderRadius::all(px(10)),
                align_self: AlignSelf::FlexStart,
                ..default()
            },
            BackgroundColor(style::CHIP),
            children![style::text("Not saved", style::SMALL, style::WARNING)],
        ));
        w.spawn(style::text(problem.to_owned(), style::TINY, style::WARNING));
    });
}

/// The words: the effect step being answered, or the status line when there is no step, then the
/// battle's two powers, then the card's own text when the step can't be put in words. At the end
/// of the game, the result.
fn words(s: &mut ChildSpawnerCommands, d: &Draw) {
    let board = d.board;
    let over = match d.play.session.waiting() {
        Waiting::Over(result) => Some(result),
        _ => None,
    };
    s.spawn((
        PromptLines,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|w| {
        if let Some(result) = over {
            w.spawn(style::text(result, style::BODY, style::TEXT));
            return;
        }
        // The Event that would do nothing is asked about first: its words take the place of the question's.
        if let Some(warned) = d.play.warning() {
            w.spawn((WarningText, style::text(warned.text.clone(), style::SMALL, style::TEXT)));
            return;
        }
        match &board.step {
            Some(step) => {
                w.spawn((StepText, style::text(step.text.clone(), style::SMALL, style::TEXT)));
            }
            None => {
                let said = declared(d).or_else(|| window_words(d));
                w.spawn((StepText, style::text(said.unwrap_or_else(|| board.status.clone()), style::SMALL, style::TEXT)));
            }
        }
        if let Some(battle) = &board.battle {
            w.spawn(style::text(battle.text.clone(), style::SMALL, style::TEXT));
        }
        if let Some(text) = board.step.as_ref().and_then(|s| s.effect_text.clone()) {
            w.spawn(style::text(text, style::SMALL, style::MUTED));
        }
    });
}

/// What the window asks, in the question's words, while one is up and the effect has no step line:
/// the effect and what it does, where the cards go, and what to do with the window's buttons.
fn window_words(d: &Draw) -> Option<String> {
    use optcg_play::popup::PopUpKind;
    let popup = crate::popup::shown(d.board)?;
    let mut said = popup.title.clone();
    fn sentence(said: &mut String, more: &str) {
        if !said.ends_with(['.', '?']) {
            said.push('.');
        }
        said.push(' ');
        said.push_str(more);
    }
    if let Some(flow) = &popup.flow {
        sentence(&mut said, flow);
    }
    if d.play.replaying() {
        return Some(said);
    }
    match (popup.kind, &popup.take, d.board.arrange.as_ref()) {
        (PopUpKind::PutBack, _, Some(view)) => {
            let n = view.cards.len();
            let end = if view.to_bottom { "last" } else { "first" };
            let button = if view.to_bottom { "Put on bottom" } else { "Put on top" };
            let what = format!("Drag the {n} cards into the order you want, the {end} card going to the very {}, then press {button}.", if view.to_bottom { "bottom" } else { "top" });
            sentence(&mut said, &what);
        }
        (PopUpKind::Trigger, _, _) => sentence(&mut said, "Use it, or not."),
        (_, Some(take), _) => {
            let up_to = if take.exact { "" } else { "up to " };
            let cards = if take.most == 1 { "card" } else { "cards" };
            let what = format!("Select {up_to}{} {cards} in the window, then press {}.", take.most, take.verb);
            sentence(&mut said, &what);
        }
        _ => {}
    }
    Some(said)
}

/// What the question says between the attacker and its target: the attack is declared and there
/// is no way back, so one of the green cards is attacked.
fn declared(d: &Draw) -> Option<String> {
    let board = d.board;
    let attacker = board.battle.as_ref()?.attacker;
    if board.phase != Phase::AttackTarget || !board.my_decision {
        return None;
    }
    let name = board.find(attacker).map_or("A card", |b| b.name.as_str());
    Some(format!(
        "{name} has declared an attack. Click a green card to choose what it attacks."
    ))
}

/// The cards the effect only shows me, small, under the words.
fn cards(s: &mut ChildSpawnerCommands, d: &mut Draw) {
    let shown = shown_cards(d);
    if shown.is_empty() {
        return;
    }
    s.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: d.row(CARD_GAP),
        row_gap: d.row(CARD_GAP),
        flex_shrink: 0.0,
        ..default()
    })
    .with_children(|row| {
        for b in &shown {
            let e = card(row, b, Size::Banner, d, Click::Read);
            row.commands().entity(e).insert(BannerCard);
        }
    });
}

/// The buttons that belong to no card, and the game-over buttons.
fn buttons(s: &mut ChildSpawnerCommands, d: &mut Draw) {
    let play = d.play;
    let waiting = play.session.waiting();
    let serial = d.buttons.serial;
    let over = matches!(waiting, Waiting::Over(_));
    // While the pop-up window is up it has the moment's buttons, and the question only its words.
    let windowed = crate::popup::shown(d.board).is_some();
    let prompt = match waiting {
        Waiting::Me => std::mem::take(&mut d.buttons.prompt),
        _ => Vec::new(),
    };
    let picks = d
        .picks
        .as_ref()
        .filter(|_| waiting == Waiting::Me && !windowed);
    let next_move = !play.replaying() && waiting == Waiting::Bot && play.speed == BotSpeed::Step;
    let warned = play.warning();
    if prompt.is_empty() && picks.is_none() && !next_move && !over && warned.is_none() {
        return;
    }
    // More buttons than the question holds scroll, beside a scrollbar that shows they do.
    s.spawn(Node {
        flex_shrink: 0.0,
        max_height: percent(70),
        column_gap: px(4),
        ..default()
    })
    .with_children(|beside| {
        let buttons = beside
            .spawn((
                PromptButtons,
                ScrollArea,
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(6),
                    row_gap: px(4),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|row| {
                if let Some(warned) = warned {
                    let (serial, index) = (warned.serial, warned.index);
                    row.spawn((
                        PlayAnywayButton,
                        style::small_button("Play it anyway", Look::Chosen),
                        observe(move |_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                            out.write(UiCommand::PlayAnyway { serial, index });
                        }),
                    ));
                    row.spawn((
                        DontPlayButton,
                        style::small_button("Don't play", Look::Plain),
                        observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                            out.write(UiCommand::DontPlay);
                        }),
                    ));
                }
                if let Some(picks) = picks {
                    send_picks_button(row, serial, picks);
                }
                for o in &prompt {
                    option_button(row, serial, o);
                }
                if next_move {
                    row.spawn((
                        style::small_button("Next AI move", Look::Chosen),
                        observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                            out.write(UiCommand::NextBotMove);
                        }),
                    ));
                }
                if over {
                    // A replay has no rematch.
                    if !play.replaying() {
                        row.spawn((
                            style::small_button("Play again", Look::Chosen),
                            observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                                out.write(UiCommand::Rematch);
                            }),
                        ));
                    }
                    row.spawn((
                        style::small_button("Back to start", Look::Plain),
                        observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                            out.write(UiCommand::BackToStart);
                        }),
                    ));
                }
            })
            .id();
        beside.spawn(scrollbar_giving_room_back(buttons));
    });
}
