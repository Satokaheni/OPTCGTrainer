//! The banner (rulings R55 and R61), a strip between the two mats, `BANNER` points tall at 1280×800
//! and only as wide as the mats. At its left are the cards of the moment, small: the card
//! resolving, either seat's, and then, while I decide and no window holds them, the cards an effect
//! only shows me, a reveal or a [Trigger] resolving. A click reads one. The rest holds the words:
//! the effect step being answered, or the status line when there is no step, with the battle line
//! joined to it by " · "; or, when the game is over, the result. Under them is one row of the
//! buttons that name no card, **Next bot move** while the bot waits for it and the game-over
//! buttons among them, and **Confirm the reveal**. While the pop-up window is up the banner keeps
//! its words, under the window, and has none of the moment's buttons. The words wrap to two lines
//! at most; anything longer scrolls inside the banner beside a scrollbar. Nothing of it spills onto
//! a mat. End turn is at the foot of the right margin, and Show everything's lists of hidden cards
//! in the panel (`panel::hidden_cards`).

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea, observe};
use optcg_play::board::CardBox;
use optcg_play::session::Waiting;

use crate::UiCommand;
use crate::board_ui::Draw;
use crate::buttons::{option_button, send_picks_button};
use crate::card::{BANNER_CARD, Click, Size, card};
use crate::driver::BotSpeed;
use crate::panel::scrollbar;
use crate::style::{self, Look};

/// The buttons in the banner: the options that name no card, End turn aside, any option whose
/// card isn't drawn, the button that sends the cards selected for a step that picks several, the
/// bot's **Next bot move** and the game-over buttons.
#[derive(Component)]
pub struct PromptButtons;

/// The banner, between the two mats.
#[derive(Component)]
pub struct Banner;

/// A small card in the banner: the card resolving, or one of a reveal's or a [Trigger]'s cards.
#[derive(Component)]
pub struct BannerCard;

/// The banner's words, with their scrollbar: each line is centered in the banner.
#[derive(Component)]
pub struct PromptLines;

/// The line saying what the effect step I'm answering does.
#[derive(Component)]
pub struct StepText;

/// The room the words have: two lines of `style::SMALL`, in points. Their text doesn't grow with
/// the window, so neither does this.
const WORDS_HEIGHT: f32 = 32.0;
/// The room beside the words that the scrollbar takes, kept on both sides so they stay centered.
const BAR: f32 = 6.0;
/// The room between the banner's cards, in points at 1280×800.
const CARD_GAP: f32 = 4.0;
/// The most of the banner's width its cards take, kept on both sides so the words stay centered.
const CARDS_SHARE: f32 = 0.4;

/// The banner, `height` points tall, between the mats in `mats`.
pub(crate) fn banner(mats: &mut ChildSpawnerCommands, height: f32, d: &mut Draw) {
    mats.spawn((
        Banner,
        Node {
            height: px(height),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(2),
            padding: UiRect::axes(px(8), px(2)),
            // What reaches past it is cut, so the banner never spills onto a mat.
            overflow: Overflow::clip(),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(style::CENTER),
        Outline::new(px(1), px(0), style::BUTTON),
        // Over the attack arrow, under the pop-up window (4), which covers it.
        GlobalZIndex(3),
    ))
    .with_children(|b| {
        // Everything in the banner scrolls together when it is taller than the strip: the buttons
        // wrap, and in the narrowest banner they take more than one row.
        b.spawn(Node {
            width: percent(100),
            height: percent(100),
            ..default()
        })
        .with_children(|row| {
            let shown = shown_cards(d);
            let room = banner_cards_width(shown.len(), d);
            row.spawn(Node {
                width: px(room),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: d.row(CARD_GAP),
                // What doesn't fit its share is cut, and still read from the log and the table.
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|cards| {
                for b in &shown {
                    let e = card(cards, b, Size::Banner, d, Click::Read);
                    cards.commands().entity(e).insert(BannerCard);
                }
            });
            row.spawn(Node {
                width: px(BAR),
                flex_shrink: 0.0,
                ..default()
            });
            let scroll = row
                .spawn((
                    BannerScroll,
                    ScrollArea,
                    Node {
                        flex_grow: 1.0,
                        min_width: px(0),
                        min_height: px(0),
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                ))
                .with_children(|s| {
                    // Free room goes above and below the content, so it sits in the middle of the
                    // strip, and none when it overflows, so the top can be scrolled to.
                    s.spawn(Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(2),
                        margin: UiRect::vertical(auto()),
                        ..default()
                    })
                    .with_children(|inner| lines(inner, d));
                })
                .id();
            row.spawn(scrollbar(scroll));
            // As wide as the cards at the left, so the words stay centered in the banner.
            row.spawn(Node {
                width: px(room),
                flex_shrink: 0.0,
                ..default()
            });
        });
    });
}

/// The boxes the banner shows (ruling R61): the card resolving until the game is over, then, while
/// I decide and no window holds them, the tray's cards. While the bot decides, only its card.
fn shown_cards(d: &Draw) -> Vec<CardBox> {
    let board = d.board;
    if matches!(d.play.session.waiting(), Waiting::Over(_)) {
        return Vec::new();
    }
    let tray = board
        .tray
        .iter()
        .filter(|_| board.my_decision && crate::popup::shown(board).is_none())
        .flat_map(|t| t.cards.iter());
    board.resolving.iter().chain(tray).cloned().collect()
}

/// How wide the banner's cards are, in points: `n` small cards side by side, at most
/// `CARDS_SHARE` of the banner's width. None draws nothing.
fn banner_cards_width(n: usize, d: &Draw) -> f32 {
    if n == 0 {
        return 0.0;
    }
    let (card_w, gap) = (
        (BANNER_CARD.0 * d.row_scale).round(),
        (CARD_GAP * d.row_scale).round(),
    );
    let whole = n as f32 * card_w + (n - 1) as f32 * gap;
    whole.min((crate::mat::width(d.mat_scale) * CARDS_SHARE).floor())
}

/// The scroll area that holds the banner's words and buttons.
#[derive(Component)]
pub struct BannerScroll;

/// The words, then the row of buttons.
fn lines(b: &mut ChildSpawnerCommands, d: &mut Draw) {
    let board = d.board;
    let play = d.play;
    let waiting = play.session.waiting();
    let serial = d.buttons.serial;
    let over = match &waiting {
        Waiting::Over(result) => Some(result.clone()),
        _ => None,
    };
    // While the pop-up window is up it has the moment's buttons, and the banner only its words.
    let windowed = crate::popup::shown(board).is_some();
    let buttons = match waiting {
        Waiting::Me => std::mem::take(&mut d.buttons.prompt),
        _ => Vec::new(),
    };
    let picks = d
        .picks
        .as_ref()
        .filter(|_| waiting == Waiting::Me && !windowed);
    let next_move = !play.replaying() && waiting == Waiting::Bot && play.speed == BotSpeed::Step;
    let effect_text = board.step.as_ref().and_then(|s| s.effect_text.clone());

    b.spawn((
        PromptLines,
        Node {
            align_self: AlignSelf::Stretch,
            flex_shrink: 1.0,
            min_height: px(0),
            max_height: px(WORDS_HEIGHT),
            ..default()
        },
    ))
    .with_children(|row| {
        row.spawn(Node {
            width: px(BAR),
            flex_shrink: 0.0,
            ..default()
        });
        let words = row
            .spawn((
                ScrollArea,
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|w| {
                if let Some(result) = &over {
                    w.spawn(style::centered(result.clone(), style::BODY, style::TEXT));
                    return;
                }
                let battle = board.battle.as_ref().map(|b| b.text.as_str());
                let join = |first: &str| match battle {
                    Some(battle) => format!("{first} · {battle}"),
                    None => first.to_owned(),
                };
                match &board.step {
                    Some(step) => {
                        w.spawn((
                            StepText,
                            style::centered(join(&step.text), style::SMALL, style::TEXT),
                        ));
                    }
                    None => {
                        w.spawn(style::centered(
                            join(&board.status),
                            style::SMALL,
                            style::TEXT,
                        ));
                    }
                }
                if let Some(text) = effect_text {
                    w.spawn(style::centered(text, style::SMALL, style::MUTED));
                }
            })
            .id();
        row.spawn(scrollbar(words));
    });

    if buttons.is_empty() && picks.is_none() && !next_move && over.is_none() {
        return;
    }
    b.spawn((
        PromptButtons,
        Node {
            max_width: percent(100),
            flex_shrink: 0.0,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(6),
            row_gap: px(2),
            ..default()
        },
    ))
    .with_children(|row| {
        if let Some(picks) = picks {
            send_picks_button(row, serial, picks);
        }
        for o in &buttons {
            option_button(row, serial, o);
        }
        if next_move {
            row.spawn((
                style::small_button("Next bot move", Look::Chosen),
                observe(|_: On<Activate>, mut out: MessageWriter<UiCommand>| {
                    out.write(UiCommand::NextBotMove);
                }),
            ));
        }
        if over.is_some() {
            // A replay has no rematch.
            if !play.replaying() {
                row.spawn((
                    style::small_button("Play again (same decks, new seed)", Look::Chosen),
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
    });
}
