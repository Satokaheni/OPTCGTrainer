//! The board's UI tree without a window: what `rebuild_board` spawns from `Play`, counted against
//! the `Board` it draws.

mod common;

use std::collections::BTreeSet;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    AttachedDon, BoardPlugin, BoardRoot, BotSpeed, CardBack, CardMenu, CardNode, CardSection,
    CenterPrompt, CostDon, DeckPile, DonDeckPile, DonGive, DonMinus, DonPicker, DonPlus,
    FlagDialog, KnownCard, LifeCard, LogLineNode, LogList, LogSection, Mat, MyHand, OptionButton,
    Pointed, PromptButtons, PutBackButton, PutBackCard, SendPicks, Status, StatusBadge, TuckedDon,
    UiCommand, Whose, Zone, ZoneName, keys,
};
use optcg_core::Action;
use optcg_core::rng::Rng;
use optcg_core::{Seat, Uid};
use optcg_play::board::{Board, CardBox};
use optcg_play::log::{collapse_repeats, counted, simple_log, visible_log};
use optcg_play::session::{First, GameSetup, Waiting};

fn board_app(dir: &std::path::Path, first: First, seed: u64) -> App {
    board_app_with(dir, first, seed, |_| {})
}

/// `board_app` with more plugins, added before the game starts.
fn board_app_with(
    dir: &std::path::Path,
    first: First,
    seed: u64,
    more: impl FnOnce(&mut App),
) -> App {
    board_app_for(dir, |app| setup(app, first, seed), more)
}

/// A board for the game `setup` makes, with more plugins added before it starts.
fn board_app_for(
    dir: &std::path::Path,
    setup: impl FnOnce(&App) -> GameSetup,
    more: impl FnOnce(&mut App),
) -> App {
    let mut app = app(dir);
    app.add_plugins(BoardPlugin);
    more(&mut app);
    let setup = setup(&app);
    send(&mut app, UiCommand::Start(setup));
    app.update();
    app.update();
    play_mut(&mut app).speed = BotSpeed::Step;
    app
}

/// Plays moves through commands until the serial reaches `to`, my picks from `rng`.
fn play_to(app: &mut App, to: u64, rng: &mut Rng) {
    for _ in 0..1_000 {
        if serial(app) >= to || matches!(play(app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        if play(app).session.waiting() == Waiting::Bot {
            send(app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(app, rng);
        }
    }
    app.update();
}

fn one<C: Component>(app: &mut App) -> Entity {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    let all: Vec<Entity> = q.iter(app.world()).collect();
    assert_eq!(all.len(), 1, "exactly one {}", std::any::type_name::<C>());
    all[0]
}

fn log_scroll(app: &mut App) -> (bool, f32) {
    let mut q = app.world_mut().query::<(&LogList, &ScrollPosition)>();
    let (list, pos) = q.single(app.world()).expect("one log list");
    (list.follow, pos.y)
}

fn set_log_scroll(app: &mut App, follow: bool, y: f32) {
    let mut q = app
        .world_mut()
        .query::<(&mut LogList, &mut ScrollPosition)>();
    let (mut list, mut pos) = q.single_mut(app.world_mut()).expect("one log list");
    list.follow = follow;
    pos.y = y;
}

/// Some card box of the table, to tell a redraw (new entities) from none.
fn first_card(app: &mut App) -> Entity {
    let mut q = app.world_mut().query_filtered::<Entity, With<CardNode>>();
    q.iter(app.world()).min().expect("a card box")
}

/// Whether `entity` lies under `root`.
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

fn card_nodes(app: &mut App) -> Vec<(Option<Uid>, optcg_cards::CardIdx)> {
    let mut q = app.world_mut().query::<&CardNode>();
    q.iter(app.world()).map(|c| (c.uid, c.card)).collect()
}

fn count<C: Component>(app: &mut App) -> usize {
    let mut q = app.world_mut().query_filtered::<(), With<C>>();
    q.iter(app.world()).count()
}

/// The boxes the board draws as cards with both trash lists closed: each trash shows only its
/// latest card, and the tray shows only while I decide (ruling R31).
fn drawn_boxes(board: &Board) -> usize {
    let tray = board.tray.as_ref().map_or(0, |t| t.cards.len());
    board.boxes().count() - board.me.trash.len() - board.opp.trash.len()
        + usize::from(!board.me.trash.is_empty())
        + usize::from(!board.opp.trash.is_empty())
        - if board.my_decision { 0 } else { tray }
}

#[test]
fn ui_tree_matches_the_board() {
    let dir = TempDir::new("ui-tree");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(9);
    let mut checked = 0;
    for _ in 0..400 {
        if serial(&app) >= 80 || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        assert_eq!(count::<BoardRoot>(&mut app), 1, "one board at a time");
        let board = play(&app).session.board(false);
        assert_eq!(
            card_nodes(&mut app).len(),
            drawn_boxes(&board),
            "one card node per drawn box at move {}",
            serial(&app)
        );
        let options = play(&app).session.options();
        let mut q = app.world_mut().query::<&OptionButton>();
        let buttons: Vec<(u64, usize)> = q.iter(app.world()).map(|b| (b.serial, b.index)).collect();
        assert!(buttons.iter().all(|&(s, _)| s == serial(&app)));
        let indexes: BTreeSet<usize> = buttons.iter().map(|&(_, i)| i).collect();
        assert_eq!(indexes.len(), buttons.len(), "no option has two buttons");
        assert!(
            indexes.is_subset(&options.iter().map(|o| o.index).collect()),
            "every button is a current option"
        );
        checked += 1;
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
        app.update();
    }
    assert!(checked >= 40, "checked {checked} positions");

    let trash = play(&app).session.board(false).me.trash.len();
    let before = card_nodes(&mut app).len();
    send(&mut app, UiCommand::ShowTrash(Some(optcg_app::Whose::Mine)));
    app.update();
    assert_eq!(
        card_nodes(&mut app).len(),
        before + trash,
        "an open trash list draws its cards"
    );
    send(&mut app, UiCommand::ShowTrash(None));
    app.update();
    assert_eq!(card_nodes(&mut app).len(), before);
}

/// Every uid the board's boxes carry: the table, the tray and the card resolving.
fn board_uids(board: &Board) -> BTreeSet<Uid> {
    board.boxes().filter_map(|b| b.uid).collect()
}

/// Review Focus 1: with show-everything off, nothing in the tree carries a card of the bot's
/// hand, deck or face-down Life, and every uid in it is one the board shows. The bot's hand is
/// backs, plus the cards I know in place of their backs: together they are as many as it holds.
#[test]
fn ui_tree_has_no_hidden_bot_cards() {
    let dir = TempDir::new("ui-hidden");
    let mut app = board_app(&dir.0, First::Bot, 11);
    let mut rng = Rng::new(4);
    let mut seen_backs = 0;
    let mut seen_known = 0;
    for _ in 0..400 {
        if serial(&app) >= 80 || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        let open = play(&app).session.board(true);
        let hidden = open
            .hidden
            .as_ref()
            .expect("show-everything lists the hidden cards");
        let secret: BTreeSet<Uid> = open
            .opp
            .hand
            .iter()
            .chain(&hidden.opp_deck)
            .chain(&hidden.opp_life)
            .filter_map(|b| b.uid)
            .collect();
        let shown = board_uids(&play(&app).session.board(false));
        for (uid, _) in card_nodes(&mut app) {
            assert!(
                uid.is_none_or(|u| !secret.contains(&u)),
                "a hidden card {uid:?} is in the tree at move {}",
                serial(&app)
            );
            assert!(
                uid.is_none_or(|u| shown.contains(&u)),
                "{uid:?} is in the tree but not on the board at move {}",
                serial(&app)
            );
        }
        let hand_count = usize::from(open.opp.hand_count);
        let known = play(&app).session.board(false).opp.hand.len();
        let backs = count::<CardBack>(&mut app);
        assert_eq!(
            count::<KnownCard>(&mut app),
            known,
            "one box per known card"
        );
        assert_eq!(
            backs + known,
            hand_count,
            "backs and known cards add up to the hand at move {}",
            serial(&app)
        );
        let mut q = app
            .world_mut()
            .query_filtered::<(), (With<CardBack>, With<CardNode>)>();
        assert_eq!(q.iter(app.world()).count(), 0, "a back carries no card");
        // Face-down Life and the decks are backs too: one per face-down Life card, none named.
        let shown_board = play(&app).session.board(false);
        let mut q = app.world_mut().query::<(&LifeCard, Has<CardNode>)>();
        let life: Vec<(bool, bool)> = q
            .iter(app.world())
            .map(|(l, named)| (l.face_up, named))
            .collect();
        assert!(
            life.iter().all(|&(up, named)| up == named),
            "only a face-up Life card names its card"
        );
        let face_down = |side: &optcg_play::board::SideBoard| {
            usize::from(side.life_count) - side.life_face_up.len()
        };
        assert_eq!(
            life.iter().filter(|&&(up, _)| !up).count(),
            face_down(&shown_board.me) + face_down(&shown_board.opp),
            "one back per face-down Life card at move {}",
            serial(&app)
        );
        let mut q = app
            .world_mut()
            .query_filtered::<(), (With<DeckPile>, With<CardNode>)>();
        assert_eq!(q.iter(app.world()).count(), 0, "a deck names no card");
        // Ruling R26: a back or a face-down card never carries a symbol.
        let mut q = app
            .world_mut()
            .query_filtered::<Entity, With<StatusBadge>>();
        let badges: Vec<Entity> = q.iter(app.world()).collect();
        let mut q = app
            .world_mut()
            .query_filtered::<(Entity, Option<&LifeCard>), Or<(
                With<CardBack>,
                With<LifeCard>,
                With<DeckPile>,
                With<DonDeckPile>,
            )>>();
        let face_down: Vec<Entity> = q
            .iter(app.world())
            .filter(|(_, life)| life.is_none_or(|l| !l.face_up))
            .map(|(e, _)| e)
            .collect();
        for back in face_down {
            assert!(
                !badges.iter().any(|&b| b == back || under(&app, b, back)),
                "a back carries a symbol at move {}",
                serial(&app)
            );
        }
        let mut q = app
            .world_mut()
            .query_filtered::<&CardNode, With<KnownCard>>();
        let known_nodes: Vec<Option<Uid>> = q.iter(app.world()).map(|c| c.uid).collect();
        assert_eq!(known_nodes.len(), known, "each known card is a card box");
        assert!(
            known_nodes.iter().all(Option::is_none),
            "a known card of the bot's hand carries no uid"
        );
        seen_backs += backs;
        seen_known += known;
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
        app.update();
    }
    assert!(seen_backs > 0);
    assert!(
        seen_known > 0,
        "some position showed a known card of the bot's hand"
    );

    let bot_hand: BTreeSet<Uid> = play(&app)
        .session
        .board(true)
        .opp
        .hand
        .iter()
        .filter_map(|b| b.uid)
        .collect();
    assert!(!bot_hand.is_empty(), "the bot holds cards");
    send(&mut app, UiCommand::ToggleShowAll);
    app.update();
    let shown: BTreeSet<Uid> = card_nodes(&mut app)
        .into_iter()
        .filter_map(|(u, _)| u)
        .collect();
    assert!(
        bot_hand.is_subset(&shown),
        "show-everything draws the bot's hand"
    );
    assert_eq!(
        count::<CardBack>(&mut app),
        0,
        "no backs with show-everything"
    );
}

/// Ruling R14: the log starts Simple, and Full shows every visible line again.
#[test]
fn the_log_switch_shows_simple_then_full() {
    let dir = TempDir::new("ui-log");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(2);
    while serial(&app) < 40 {
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
    }
    app.update();
    let log = play(&app).session.log().to_vec();
    let simple = collapse_repeats(simple_log(visible_log(&log, false))).len();
    let full = visible_log(&log, false).len();
    assert!(simple < full);
    assert!(play(&app).simple_log, "the log starts Simple");
    assert_eq!(count::<LogLineNode>(&mut app), simple);
    send(&mut app, UiCommand::ToggleLogDetail);
    app.update();
    assert_eq!(count::<LogLineNode>(&mut app), full);
    send(&mut app, UiCommand::ToggleLogDetail);
    app.update();
    assert_eq!(count::<LogLineNode>(&mut app), simple);
}

/// A redraw (ten in a row here) leaves the log section alone: the same entity, the same scroll.
#[test]
fn the_log_keeps_its_scroll_across_redraws() {
    let dir = TempDir::new("ui-log-keep");
    let mut app = board_app(&dir.0, First::Me, 5);
    play_to(&mut app, 30, &mut Rng::new(3));
    let section = one::<LogSection>(&mut app);
    set_log_scroll(&mut app, false, 37.0);
    let root = one::<BoardRoot>(&mut app);
    let before = first_card(&mut app);
    for _ in 0..10 {
        play_mut(&mut app).dirty = true;
        app.update();
    }
    assert_ne!(first_card(&mut app), before, "the table was drawn again");
    assert_eq!(one::<LogSection>(&mut app), section, "the same log section");
    assert!(under(&app, section, root), "still in the board");
    assert_eq!(log_scroll(&mut app), (false, 37.0), "and keeps its scroll");
}

/// Scrolled up, new lines leave the view where it is; at the bottom, the view follows them.
#[test]
fn the_log_follows_only_at_the_bottom() {
    let dir = TempDir::new("ui-log-follow");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(3);
    play_to(&mut app, 20, &mut rng);
    set_log_scroll(&mut app, false, 37.0);
    let lines = count::<LogLineNode>(&mut app);
    play_to(&mut app, 40, &mut rng);
    assert!(count::<LogLineNode>(&mut app) > lines, "lines were added");
    assert_eq!(log_scroll(&mut app), (false, 37.0), "scrolled up, it stays");
    set_log_scroll(&mut app, true, 37.0);
    play_to(&mut app, 60, &mut rng);
    let (follow, y) = log_scroll(&mut app);
    assert!(
        follow && y > 1.0e30,
        "at the bottom, it goes to the newest line"
    );
}

/// Clicks go through the widgets' own `Activate`: a card opens its menu (and a second click
/// closes it), Esc closes it, and a button in the center prompt plays its move.
#[test]
fn clicks_select_cards_and_play_options() {
    let dir = TempDir::new("ui-clicks");
    let mut app = board_app(&dir.0, First::Me, 5);
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, keys);
    let leader = play(&app)
        .session
        .board(false)
        .me
        .leader
        .uid
        .expect("my Leader has a uid");
    let card = card_entity(&mut app, leader);
    activate(&mut app, card);
    assert_eq!(play(&app).selected, Some(leader));
    assert_eq!(menus(&mut app), vec![leader], "its menu is open");
    let card = card_entity(&mut app, leader);
    activate(&mut app, card);
    assert_eq!(play(&app).selected, None, "a second click closes it");
    assert!(menus(&mut app).is_empty());
    let leader_card = play(&app).session.board(false).me.leader.card;
    assert_eq!(
        card_shown(&mut app),
        Some(leader_card),
        "the Card section keeps the card under the pointer"
    );

    send(&mut app, UiCommand::Select(leader));
    app.update();
    press_escape(&mut app);
    assert_eq!(play(&app).selected, None, "Esc closes it");
    assert!(menus(&mut app).is_empty());

    // The mulligan's choices name no card: their buttons are in the center prompt.
    let now = serial(&app);
    let keep = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| o.card.is_none())
        .expect("the mulligan offers a choice that names no card");
    let button = option_entity(&mut app, keep.index);
    assert!(under_a::<PromptButtons>(&mut app, button), "{}", keep.label);
    activate(&mut app, button);
    assert_eq!(serial(&app), now + 1, "the option was played");
}

/// Triggers a widget's `Activate`, as a click does, and runs the update that follows.
fn activate(app: &mut App, entity: Entity) {
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity });
    app.update();
}

fn press_escape(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    app.update();
}

/// The box of the card `uid`.
fn card_entity(app: &mut App, uid: Uid) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    q.iter(app.world())
        .find(|(_, c)| c.uid == Some(uid))
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("card {uid} is drawn"))
}

/// The cards whose menus are open.
fn menus(app: &mut App) -> Vec<Uid> {
    let mut q = app.world_mut().query::<&CardMenu>();
    q.iter(app.world()).map(|m| m.uid).collect()
}

/// Whether `entity` lies under an entity with `C`.
fn under_a<C: Component>(app: &mut App, entity: Entity) -> bool {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    let roots: Vec<Entity> = q.iter(app.world()).collect();
    roots.into_iter().any(|root| under(app, entity, root))
}

/// The flag dialog holds the bot; Save writes the note, Esc and Cancel write nothing.
#[test]
fn the_flag_dialog_holds_the_bot_and_saves_or_cancels() {
    let dir = TempDir::new("ui-flag");
    let mut app = board_app(&dir.0, First::Bot, 5);
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, keys);
    play_mut(&mut app).speed = BotSpeed::Fast;
    send(&mut app, UiCommand::OpenFlag);
    app.update();
    assert_eq!(count::<FlagDialog>(&mut app), 1);
    updates(&mut app, 20);
    assert_eq!(serial(&app), 0, "the bot waits while the dialog is open");
    assert_eq!(
        count::<FlagDialog>(&mut app),
        1,
        "a redraw keeps the dialog"
    );

    send(
        &mut app,
        UiCommand::SaveFlag("the bot skipped a block".to_owned()),
    );
    app.update();
    app.update();
    let flags = &play(&app).session.playtest().flags;
    assert_eq!(flags.len(), 1);
    assert_eq!(flags[0].note, "the bot skipped a block");
    assert_eq!(flags[0].decision, 0, "the flag is on the moment Zach saw");
    assert_eq!(count::<FlagDialog>(&mut app), 0);
    updates(&mut app, 5);
    assert!(serial(&app) >= 1, "the bot moves again");

    for close in ["Esc", "Cancel"] {
        send(&mut app, UiCommand::OpenFlag);
        app.update();
        assert_eq!(count::<FlagDialog>(&mut app), 1);
        if close == "Esc" {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Escape);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
        } else {
            send(&mut app, UiCommand::CloseFlag);
        }
        app.update();
        app.update();
        assert!(!play(&app).flag_open, "{close} closes the dialog");
        assert_eq!(count::<FlagDialog>(&mut app), 0);
        assert_eq!(
            play(&app).session.playtest().flags.len(),
            1,
            "{close} saves no flag"
        );
    }
}

/// The texts the log list draws, in order.
fn log_texts(app: &mut App) -> Vec<String> {
    let mut lists = app.world_mut().query_filtered::<&Children, With<LogList>>();
    let lines: Vec<Entity> = lists
        .single(app.world())
        .expect("one log list")
        .iter()
        .collect();
    lines
        .into_iter()
        .map(|line| {
            let mut stack = vec![line];
            let mut text = None;
            while let Some(e) = stack.pop() {
                if let Some(t) = app.world().get::<Text>(e) {
                    text = Some(t.0.clone());
                    break;
                }
                if let Some(children) = app.world().get::<Children>(e) {
                    stack.extend(children.iter());
                }
            }
            text.expect("a log line has its text")
        })
        .collect()
}

/// The texts the log list should draw for `app`'s game: Simple, repeats counted.
fn wanted_texts(app: &App) -> Vec<String> {
    let log = play(app).session.log().to_vec();
    collapse_repeats(simple_log(visible_log(&log, false)))
        .into_iter()
        .map(|(l, n)| counted(l, n))
        .collect()
}

/// A new game, by Rematch or by Continue, starts its log list again: no line of the old game
/// stays, even when the new log is already longer than the old one.
#[test]
fn a_new_game_starts_a_new_log() {
    let dir = TempDir::new("ui-rematch");
    let mut app = board_app(&dir.0, First::Me, 5);
    play_to(&mut app, 40, &mut Rng::new(3));
    let long_game = dir.0.join(play(&app).session.file_name());
    assert!(log_texts(&mut app).len() > 5);
    assert_eq!(log_texts(&mut app), wanted_texts(&app));

    send(&mut app, UiCommand::Rematch);
    app.update();
    app.update();
    assert_eq!(serial(&app), 0);
    play_to(&mut app, 2, &mut Rng::new(4));
    assert_eq!(
        log_texts(&mut app),
        wanted_texts(&app),
        "the rematch's lines only"
    );

    send(&mut app, UiCommand::Continue(long_game));
    app.update();
    app.update();
    assert!(serial(&app) >= 40, "the long game is back");
    assert_eq!(
        log_texts(&mut app),
        wanted_texts(&app),
        "the continued game's lines only"
    );
}

/// Hover changes only the Card section: the table's boxes and an open menu stay the same
/// entities, and the section shows the card pointed at.
#[test]
fn hover_changes_the_card_section_only() {
    let dir = TempDir::new("ui-hover");
    let mut app = board_app(&dir.0, First::Me, 5);
    let board = play(&app).session.board(false);
    let leader = board.me.leader.uid.expect("my Leader has a uid");
    send(&mut app, UiCommand::Select(leader));
    app.update();
    let root = one::<BoardRoot>(&mut app);
    let drawn = first_card(&mut app);
    let menu = one::<CardMenu>(&mut app);
    let other = board.opp.leader.card;
    send(&mut app, UiCommand::Hover(Some(other.into())));
    app.update();
    assert_eq!(first_card(&mut app), drawn, "no redraw on hover");
    assert_eq!(one::<CardMenu>(&mut app), menu, "the open menu stays");
    assert_eq!(one::<BoardRoot>(&mut app), root);
    assert_eq!(card_shown(&mut app), Some(other));
    send(&mut app, UiCommand::Hover(None));
    app.update();
    assert_eq!(first_card(&mut app), drawn);
    assert_eq!(one::<CardMenu>(&mut app), menu);
}

/// Every text in the tree.
fn texts(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query::<&Text>();
    q.iter(app.world()).map(|t| t.0.clone()).collect()
}

fn card_shown(app: &mut App) -> Option<optcg_cards::CardIdx> {
    let mut q = app.world_mut().query::<&CardSection>();
    q.single(app.world()).expect("one card section").shown()
}

/// Review Focus 1: a bot hand card hovered and selected with show-everything on is forgotten
/// when it goes off (layer 1), and a stale hover or selection of a card the board doesn't show
/// is never drawn (layer 2).
#[test]
fn turning_show_everything_off_forgets_hidden_cards() {
    let dir = TempDir::new("ui-forget");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(3);
    // From move 30, the first position where the bot holds a card whose name nothing on the
    // screen says, not even another copy's name.
    let mut secret = None;
    for to in (30..200).step_by(2) {
        play_to(&mut app, to, &mut rng);
        let said = texts(&mut app);
        let shown_cards: BTreeSet<optcg_cards::CardIdx> = play(&app)
            .session
            .board(false)
            .boxes()
            .map(|c| c.card)
            .collect();
        secret = play(&app)
            .session
            .board(true)
            .opp
            .hand
            .into_iter()
            .find(|b| !shown_cards.contains(&b.card) && !said.iter().any(|t| t.contains(&b.name)));
        if secret.is_some() {
            break;
        }
    }
    let secret = secret.expect("the bot holds a card the screen doesn't name");
    send(&mut app, UiCommand::ToggleShowAll);
    app.update();
    let (uid, card) = (secret.uid.expect("a uid with show-everything"), secret.card);
    let name = secret.name.clone();

    let pointed = Pointed {
        card,
        uid: Some(uid),
    };
    send(&mut app, UiCommand::Select(uid));
    send(&mut app, UiCommand::Hover(Some(pointed)));
    app.update();
    assert_eq!(
        card_shown(&mut app),
        Some(card),
        "shown while show-everything is on"
    );

    send(&mut app, UiCommand::ToggleShowAll);
    app.update();
    assert_eq!(play(&app).hovered, None, "the hover is forgotten");
    assert_eq!(play(&app).selected, None, "the selection is forgotten");
    assert_ne!(
        card_shown(&mut app),
        Some(card),
        "the Card section lets it go"
    );
    assert!(menus(&mut app).is_empty(), "no menu stays open");
    assert!(
        !texts(&mut app).iter().any(|t| t.contains(&name)),
        "{name} is nowhere"
    );

    // Layer 2 alone: stale values that name the hidden card are never drawn.
    play_mut(&mut app).hovered = Some(pointed);
    play_mut(&mut app).selected = Some(uid);
    play_mut(&mut app).dirty = true;
    app.update();
    assert_ne!(
        card_shown(&mut app),
        Some(card),
        "a stale hover isn't shown"
    );
    assert!(
        menus(&mut app).is_empty(),
        "a stale selection opens no menu"
    );
    assert!(
        !texts(&mut app).iter().any(|t| t.contains(&name)),
        "{name} is nowhere"
    );
}

fn option_entity(app: &mut App, index: usize) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let all: Vec<Entity> = q
        .iter(app.world())
        .filter(|(_, b)| b.index == index)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(all.len(), 1, "option {index} has one button");
    all[0]
}

/// End turn is always reachable: whenever it's offered, its button is the last thing in the
/// prompt, right over my hand, however many cards and moves there are.
#[test]
fn end_turn_closes_the_prompt() {
    let dir = TempDir::new("ui-end-turn");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(3);
    let (mut seen, mut busiest) = (0, 0);
    for _ in 0..1_000 {
        if serial(&app) >= 200 || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        let options = play(&app).session.options();
        if let Some(end) = options.iter().find(|o| o.label == "End turn") {
            let button = option_entity(&mut app, end.index);
            let prompt = one::<CenterPrompt>(&mut app);
            let spot = parent(&app, button);
            assert_eq!(
                parent(&app, spot),
                prompt,
                "End turn is in the prompt at move {}",
                serial(&app)
            );
            let last = app
                .world()
                .get::<Children>(prompt)
                .and_then(|c| c.iter().last());
            assert_eq!(last, Some(spot), "at its end");
            // The prompt's part of the left column comes right before my hand.
            let room = parent(&app, prompt);
            let column = parent(&app, room);
            let hand = one::<MyHand>(&mut app);
            assert_eq!(
                app.world()
                    .get::<Children>(column)
                    .and_then(|c| c.iter().last()),
                Some(hand),
                "my hand closes the left column"
            );
            assert_eq!(
                child_index(&app, hand),
                child_index(&app, room) + 1,
                "right after the prompt"
            );
            seen += 1;
            busiest = busiest.max(options.len());
        }
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
        app.update();
    }
    assert!(seen >= 10, "End turn was offered {seen} times");
    assert!(
        busiest >= 12,
        "the busiest Main phase had {busiest} options"
    );
}

fn wheel(app: &mut App, entity: Entity, y: f32) {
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
        x: 0.0,
        y,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        phase: TouchPhase::Moved,
    });
}

fn sized(app: &mut App, entity: Entity, size: Vec2, content: Vec2) {
    let mut node = app
        .world_mut()
        .get_mut::<ComputedNode>(entity)
        .expect("a laid-out node");
    node.size = size;
    node.content_size = content;
    node.inverse_scale_factor = 1.0;
}

fn scroll_y(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<ScrollPosition>(entity)
        .expect("scrolls")
        .y
}

/// The wheel over the log scrolls the log, and over the Card section scrolls the section's area;
/// neither moves the other.
#[test]
fn the_wheel_scrolls_the_log_and_the_card_section_apart() {
    let dir = TempDir::new("ui-wheel");
    let mut app = board_app_with(&dir.0, First::Me, 5, |app| {
        app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
        // A pointer event's way up reads `Window`, which has no id without a window plugin;
        // unregistered, the event would stop at the entity it was sent to.
        app.world_mut().register_component::<bevy::window::Window>();
    });
    play_to(&mut app, 30, &mut Rng::new(3));
    let log = one::<LogList>(&mut app);
    let section = one::<CardSection>(&mut app);
    let area = app
        .world()
        .get::<ChildOf>(section)
        .expect("the section is in its scroll area")
        .parent();
    assert!(
        app.world()
            .get::<bevy::ui_widgets::ScrollArea>(area)
            .is_some()
    );
    set_log_scroll(&mut app, false, 0.0);
    // Layout doesn't run without a window, so the sizes are set by hand: each area is 400 px
    // taller than its own height.
    sized(
        &mut app,
        log,
        Vec2::new(300.0, 200.0),
        Vec2::new(300.0, 600.0),
    );
    sized(
        &mut app,
        area,
        Vec2::new(300.0, 300.0),
        Vec2::new(300.0, 700.0),
    );
    let line = app
        .world()
        .get::<Children>(log)
        .and_then(|c| c.iter().next())
        .expect("a log line");

    wheel(&mut app, line, -100.0);
    assert_eq!((scroll_y(&app, log), scroll_y(&app, area)), (100.0, 0.0));
    wheel(&mut app, section, -100.0);
    assert_eq!(
        (scroll_y(&app, log), scroll_y(&app, area)),
        (100.0, 100.0),
        "over the Card section, the section scrolls"
    );
    wheel(&mut app, line, -1000.0);
    assert_eq!(
        (scroll_y(&app, log), scroll_y(&app, area)),
        (400.0, 100.0),
        "the log stops at its end, and the section stays"
    );
    wheel(&mut app, line, 100.0);
    assert_eq!((scroll_y(&app, log), scroll_y(&app, area)), (300.0, 100.0));
}

/// The entity of the button whose label is `label`.
fn button_labelled(app: &mut App, label: &str) -> Option<Entity> {
    let mut q = app.world_mut().query::<(&Text, &ChildOf)>();
    q.iter(app.world())
        .find(|(t, _)| t.0 == label)
        .map(|(_, parent)| parent.parent())
}

fn click(app: &mut App, label: &str) {
    let button = button_labelled(app, label).unwrap_or_else(|| panic!("a {label} button"));
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity: button });
    app.update();
    app.update();
}

/// Concede takes two clicks: the first only arms it, and any other command disarms it.
#[test]
fn concede_takes_two_clicks() {
    let dir = TempDir::new("ui-concede");
    let mut app = board_app(&dir.0, First::Me, 5);
    let again = "Concede? Click again";
    let not_over = |app: &App| !matches!(play(app).session.waiting(), Waiting::Over(_));

    click(&mut app, "Concede");
    assert!(not_over(&app), "the first click only arms it");
    assert!(button_labelled(&mut app, again).is_some(), "it asks again");

    send(&mut app, UiCommand::ToggleLogDetail);
    app.update();
    app.update();
    assert!(
        button_labelled(&mut app, again).is_none(),
        "another command disarms it"
    );
    assert!(button_labelled(&mut app, "Concede").is_some());
    click(&mut app, "Concede");
    assert!(not_over(&app), "so the next click arms it again");

    click(&mut app, again);
    assert!(!not_over(&app), "the second click concedes");
    let saved = optcg_play::playtest::Playtest::load(&dir.0.join(play(&app).session.file_name()))
        .expect("the game is saved");
    assert!(saved.result.is_some(), "the saved file is finished");
}

/// Enter in the flag dialog saves the note typed in it. The key comes in as a window sends it, a
/// `KeyboardInput` message read by Bevy's own input plugin.
#[test]
fn enter_in_the_flag_dialog_saves_the_note() {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::text::EditableText;
    let dir = TempDir::new("ui-enter");
    let mut app = board_app_with(&dir.0, First::Me, 5, |app| {
        app.add_plugins(bevy::input::InputPlugin)
            .add_systems(Update, keys);
    });
    send(&mut app, UiCommand::OpenFlag);
    app.update();
    let mut q = app
        .world_mut()
        .query_filtered::<&mut EditableText, With<bevy::ui_widgets::TextInput>>();
    q.single_mut(app.world_mut())
        .expect("the dialog's note field")
        .editor_mut()
        .set_text("the counter step was skipped");
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Enter,
            logical_key: Key::Enter,
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
    app.update();
    let flags = &play(&app).session.playtest().flags;
    assert_eq!(flags.len(), 1, "Enter saved a flag");
    assert_eq!(flags[0].note, "the counter step was skipped");
    assert!(!play(&app).flag_open);
    assert_eq!(count::<FlagDialog>(&mut app), 0);
}

fn parent(app: &App, entity: Entity) -> Entity {
    app.world()
        .get::<ChildOf>(entity)
        .expect("a parent")
        .parent()
}

fn child_index(app: &App, entity: Entity) -> usize {
    let siblings = app
        .world()
        .get::<Children>(parent(app, entity))
        .expect("siblings");
    siblings
        .iter()
        .position(|e| e == entity)
        .expect("among its siblings")
}

/// The zone of `whose` named `name`.
fn zone(app: &mut App, whose: Whose, name: ZoneName) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Zone)>();
    q.iter(app.world())
        .find(|(_, z)| z.whose == whose && z.name == name)
        .map(|(e, _)| e)
        .expect("the zone is drawn")
}

/// The cost area holds one DON!! card per DON!! there, the rested ones turned sideways, and each
/// card with DON!! attached has them tucked under it, as many as it carries (five drawn at most).
#[test]
fn don_is_drawn_as_cards() {
    let dir = TempDir::new("ui-don");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(3);
    let (mut rested_seen, mut attached_seen) = (0, 0);
    for _ in 0..1_000 {
        if serial(&app) >= 160 || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        let board = play(&app).session.board(false);
        for (whose, side) in [(Whose::Mine, &board.me), (Whose::Bots, &board.opp)] {
            let area = zone(&mut app, whose, ZoneName::CostArea);
            let mut q = app.world_mut().query::<(Entity, &CostDon, &UiTransform)>();
            let dons: Vec<(bool, bool)> = q
                .iter(app.world())
                .filter(|(e, _, _)| under(&app, *e, area))
                .map(|(_, d, t)| (d.rested, t.rotation != Rot2::IDENTITY))
                .collect();
            assert_eq!(
                dons.len(),
                usize::from(side.don_active + side.don_rested),
                "{whose:?} at move {}",
                serial(&app)
            );
            assert_eq!(
                dons.iter().filter(|(rested, _)| *rested).count(),
                usize::from(side.don_rested)
            );
            assert!(
                dons.iter().all(|(rested, turned)| rested == turned),
                "the rested ones, and only they, lie sideways"
            );
            rested_seen += usize::from(side.don_rested);
        }
        let on_mats = [(Whose::Mine, &board.me), (Whose::Bots, &board.opp)]
            .into_iter()
            .flat_map(|(whose, side)| {
                std::iter::once(&side.leader)
                    .chain(&side.characters)
                    .chain(&side.stage)
                    .map(move |b| (whose, b))
            });
        for (whose, b) in on_mats {
            let uid = b.uid.expect("a card on a mat has a uid");
            let mut q = app.world_mut().query::<(Entity, &Mat)>();
            let mat = q
                .iter(app.world())
                .find(|(_, m)| m.0 == whose)
                .map(|(e, _)| e)
                .expect("a mat");
            let mut q = app.world_mut().query::<(Entity, &CardNode)>();
            let cards: Vec<Entity> = q
                .iter(app.world())
                .filter(|(_, c)| c.uid == Some(uid))
                .map(|(e, _)| e)
                .collect();
            let card = cards
                .into_iter()
                .find(|&e| under(&app, e, mat))
                .unwrap_or_else(|| panic!("{} is on its mat", b.name));
            let slot = parent(&app, card);
            let mut q = app.world_mut().query::<(Entity, &AttachedDon, &ChildOf)>();
            let attached: Vec<(Entity, u8)> = q
                .iter(app.world())
                .filter(|(_, _, p)| p.parent() == slot)
                .map(|(e, a, _)| (e, a.count))
                .collect();
            if b.don == 0 {
                assert!(attached.is_empty(), "{} carries no DON!!", b.name);
                continue;
            }
            assert_eq!(attached.len(), 1, "{}", b.name);
            let (strip, count) = attached[0];
            assert_eq!(count, b.don, "{}", b.name);
            let mut q = app
                .world_mut()
                .query_filtered::<&ChildOf, With<TuckedDon>>();
            let tucked = q.iter(app.world()).filter(|p| p.parent() == strip).count();
            assert_eq!(tucked, usize::from(b.don.min(5)), "{}", b.name);
            assert!(
                texts_under(&mut app, slot).contains(&format!("×{}", b.don)),
                "{}'s count is shown",
                b.name
            );
            attached_seen += 1;
        }
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
        app.update();
    }
    assert!(rested_seen > 0, "some DON!! were rested");
    assert!(attached_seen > 0, "some cards carried DON!!");
}

/// The texts under `root`.
fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let all: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
    all.into_iter()
        .filter(|(e, _)| under(app, *e, root))
        .map(|(_, t)| t)
        .collect()
}

/// Sends a primary click on `entity`, as picking does.
fn click_on(app: &mut App, entity: Entity) {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerClick};
    use bevy::picking::pointer::{Location, PointerButton, PointerId};
    let location = Location {
        target: NormalizedRenderTarget::None {
            width: 1280,
            height: 800,
        },
        position: Vec2::ZERO,
    };
    app.world_mut().write_message(PointerClick {
        entity,
        pointer: Pointer::new(PointerId::Mouse, location),
        button: PointerButton::Primary,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        duration: std::time::Duration::from_millis(80),
        count: 1,
    });
    app.update();
}

/// Ruling R21: a click on a card opens its menu right beside it, holding that card's options and
/// then its why-not lines in muted text; a click on a menu button plays it; a click elsewhere and
/// Esc close it.
#[test]
fn clicking_a_card_opens_its_menu_beside_it() {
    let dir = TempDir::new("ui-menu");
    let mut app = board_app(&dir.0, First::Me, 5);
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, keys);
    let mut rng = Rng::new(3);
    let (mut with_options, mut why_only) = (None, None);
    for _ in 0..2_000 {
        assert!(
            !matches!(play(&app).session.waiting(), Waiting::Over(_)),
            "the game reached cards to check"
        );
        if play(&app).session.waiting() == Waiting::Me
            && play(&app).session.board(false).phase == optcg_core::Phase::Main
        {
            let board = play(&app).session.board(false);
            let options = play(&app).session.options();
            let mine = std::iter::once(&board.me.leader)
                .chain(&board.me.characters)
                .chain(&board.me.hand);
            for b in mine {
                let uid = b.uid.expect("my cards have uids");
                let named = options.iter().filter(|o| o.card == Some(uid)).count();
                let why = play(&app).session.why_not(uid, false);
                if named > 0 && !why.is_empty() {
                    with_options = Some(uid);
                } else if named == 0 && !why.is_empty() {
                    why_only = Some(uid);
                }
            }
            if with_options.is_some() && why_only.is_some() {
                break;
            }
            with_options = None;
            why_only = None;
        }
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
    }
    let (with_options, why_only) = (
        with_options.expect("a card with moves and reasons"),
        why_only.expect("a card with only reasons"),
    );
    app.update();

    for uid in [with_options, why_only] {
        let card = card_entity(&mut app, uid);
        activate(&mut app, card);
        assert_eq!(menus(&mut app), vec![uid]);
        let menu = one::<CardMenu>(&mut app);
        let card = card_entity(&mut app, uid);
        assert_eq!(
            parent(&app, menu),
            parent(&app, card),
            "the menu sits in the card's own slot"
        );
        assert_eq!(
            app.world().get::<GlobalZIndex>(menu),
            Some(&GlobalZIndex(5)),
            "drawn above the table"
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
        let mut all: Vec<(Entity, usize)> =
            q.iter(app.world()).map(|(e, b)| (e, b.index)).collect();
        // The DON!! picker's button is the one button of "Give 1 DON!!" (ruling R27).
        let mut q = app.world_mut().query::<(Entity, &DonGive)>();
        all.extend(q.iter(app.world()).map(|(e, b)| (e, b.index)));
        let mut held: Vec<usize> = all
            .iter()
            .filter(|(e, _)| under(&app, *e, menu))
            .map(|&(_, i)| i)
            .collect();
        held.sort();
        assert_eq!(held, want, "the menu holds the card's options");
        let why = play(&app).session.why_not(uid, false);
        let mut q = app.world_mut().query::<(Entity, &Text, &TextColor)>();
        let muted: Vec<String> = q
            .iter(app.world())
            .filter(|(e, _, c)| c.0 == optcg_app::style::MUTED && under(&app, *e, menu))
            .map(|(_, t, _)| t.0.clone())
            .collect();
        assert_eq!(muted, why, "then its why-not lines, muted");
    }

    // Esc, a click elsewhere and a second click on the card each close it.
    press_escape(&mut app);
    assert!(menus(&mut app).is_empty(), "Esc closes it");
    let card = card_entity(&mut app, with_options);
    activate(&mut app, card);
    let hand = one::<MyHand>(&mut app);
    click_on(&mut app, hand);
    assert!(menus(&mut app).is_empty(), "a click elsewhere closes it");
    let card = card_entity(&mut app, with_options);
    activate(&mut app, card);
    let menu = one::<CardMenu>(&mut app);
    click_on(&mut app, menu);
    assert_eq!(
        menus(&mut app),
        vec![with_options],
        "a click in the menu keeps it"
    );
    let card = card_entity(&mut app, with_options);
    click_on(&mut app, card);
    assert_eq!(
        menus(&mut app),
        vec![with_options],
        "a click on the card is the card's own"
    );

    // A menu button plays its option. The DON!! picker's button is one too (ruling R27).
    let now = serial(&app);
    let menu = one::<CardMenu>(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, Or<(With<OptionButton>, With<DonGive>)>>();
    let all: Vec<Entity> = q.iter(app.world()).collect();
    let button = all
        .into_iter()
        .find(|&e| under(&app, e, menu))
        .expect("a button in the menu");
    activate(&mut app, button);
    assert_eq!(serial(&app), now + 1, "the menu's button played its option");
    assert!(menus(&mut app).is_empty(), "a move closes the menu");
}

/// Where an option's button is.
#[derive(Debug, PartialEq)]
enum Place {
    Prompt,
    EndTurn,
    Menu(Uid),
    /// The DON!! picker in a card's menu.
    Picker(Uid),
}

/// Every option button drawn now, with where it is. A DON!! picker's button counts as the button
/// of its "Give 1 DON!!" option (ruling R27).
fn placed_buttons(app: &mut App) -> Vec<(usize, Place)> {
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let mut buttons: Vec<(Entity, usize, bool)> = q
        .iter(app.world())
        .map(|(e, b)| (e, b.index, false))
        .collect();
    let mut q = app.world_mut().query::<(Entity, &DonGive)>();
    buttons.extend(q.iter(app.world()).map(|(e, b)| (e, b.index, true)));
    buttons
        .into_iter()
        .map(|(button, index, picker)| {
            let mut at = button;
            loop {
                let w = app.world();
                if let Some(menu) = w.get::<CardMenu>(at) {
                    let place = if picker {
                        Place::Picker(menu.uid)
                    } else {
                        Place::Menu(menu.uid)
                    };
                    return (index, place);
                }
                if w.get::<PromptButtons>(at).is_some() {
                    return (index, Place::Prompt);
                }
                if w.get::<CenterPrompt>(at).is_some() {
                    return (index, Place::EndTurn);
                }
                at = w
                    .get::<ChildOf>(at)
                    .unwrap_or_else(|| panic!("option {index}'s button is in no place"))
                    .parent();
            }
        })
        .collect()
}

/// Checks my decision: every option has exactly one button, placed beside what it acts on.
/// Opens the menu of each card drawn with a uid in turn. Returns how many buttons were in menus.
fn one_button_each(app: &mut App) -> usize {
    let options = play(app).session.options();
    let at = format!("move {}", serial(app));
    if play(app).session.board(false).arrange.is_some() {
        assert_eq!(
            count::<OptionButton>(app),
            0,
            "{at}: the put-back has no option buttons"
        );
        assert_eq!(
            count::<PutBackButton>(app),
            1,
            "{at}: but one button for the order"
        );
        return 0;
    }
    assert_eq!(play(app).selected, None);
    // A step that picks several cards (ruling R39): each pick is reached by selecting its card,
    // which is drawn, and the step has its one send button.
    let many = play(app).session.board(false).many;
    let picked_by_card: Vec<usize> = options
        .iter()
        .filter(|o| {
            o.card
                .is_some_and(|u| many.as_ref().is_some_and(|m| m.cards.contains(&u)))
        })
        .map(|o| o.index)
        .collect();
    assert_eq!(
        count::<SendPicks>(app),
        usize::from(many.is_some()),
        "{at}: a send button for a step that picks several"
    );
    let drawn: Vec<Uid> = card_nodes(app).into_iter().filter_map(|(u, _)| u).collect();
    for card in many.iter().flat_map(|m| &m.cards) {
        assert!(drawn.contains(card), "{at}: card {card} can be selected");
    }
    let mut placed = placed_buttons(app);
    let mut q = app.world_mut().query::<&CardNode>();
    let mut cards: Vec<Uid> = q.iter(app.world()).filter_map(|c| c.uid).collect();
    cards.sort();
    cards.dedup();
    let mut in_menus = 0;
    for &uid in &cards {
        send(app, UiCommand::Select(uid));
        app.update();
        for (index, place) in placed_buttons(app) {
            if let Place::Menu(_) | Place::Picker(_) = place {
                in_menus += 1;
                placed.push((index, place));
            }
        }
    }
    send(app, UiCommand::Deselect);
    app.update();
    for o in &options {
        let here: Vec<&Place> = placed
            .iter()
            .filter(|(i, _)| *i == o.index)
            .map(|(_, p)| p)
            .collect();
        if picked_by_card.contains(&o.index) {
            assert!(here.is_empty(), "{at}: {} is picked by its card", o.label);
            continue;
        }
        assert_eq!(
            here.len(),
            1,
            "{at}: {} has {} buttons",
            o.label,
            here.len()
        );
        if let Action::AttachDon(uid) = o.action {
            assert_eq!(
                here[0],
                &Place::Picker(uid),
                "{at}: {}'s button is the DON!! picker in its menu",
                o.label
            );
        }
        let ok = match (here[0], o.card) {
            (Place::Picker(on), Some(uid)) => *on == uid,
            (Place::EndTurn, None) => o.label == "End turn",
            (Place::Prompt, None) => o.label != "End turn",
            (Place::Prompt, Some(uid)) => !cards.contains(&uid),
            (Place::Menu(on), Some(uid)) => *on == uid,
            _ => false,
        };
        assert!(ok, "{at}: {} sits at {:?}", o.label, here[0]);
    }
    assert_eq!(
        placed.len() + picked_by_card.len(),
        options.len(),
        "{at}: no button for anything else"
    );
    in_menus
}

/// Ruling R21 over a few hundred of my decisions in random games, both decks in both seats.
#[test]
fn every_option_has_one_button() {
    let dir = TempDir::new("ui-one-button");
    let (mut decisions, mut in_menus, mut many) = (0, 0, 0);
    for (mine, bots, me, seed) in [
        ("rocks", "buggy_user", Seat::P0, 5),
        ("rocks", "buggy_user", Seat::P1, 6),
        ("buggy_user", "rocks", Seat::P0, 7),
        ("buggy_user", "rocks", Seat::P1, 8),
    ] {
        let mut app = board_app_for(
            &dir.0,
            |app| GameSetup {
                mine: deck(app, mine),
                bots: deck(app, bots),
                me,
                first: First::CoinFlip,
                seed,
            },
            |_| {},
        );
        let mut rng = Rng::new(seed);
        let mut here = 0;
        for _ in 0..4_000 {
            if here >= 120 || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
                break;
            }
            if play(&app).session.waiting() == Waiting::Me {
                in_menus += one_button_each(&mut app);
                many += usize::from(play(&app).session.board(false).many.is_some());
                here += 1;
                if play(&app).session.board(false).arrange.is_some() {
                    let button = one::<PutBackButton>(&mut app);
                    activate(&mut app, button);
                } else {
                    update_choosing(&mut app, &mut rng);
                }
            } else {
                send(&mut app, UiCommand::NextBotMove);
                app.update();
            }
            app.update();
        }
        decisions += here;
    }
    assert!(decisions >= 300, "{decisions} of my decisions checked");
    assert!(in_menus >= 200, "{in_menus} buttons were in card menus");
    assert!(many >= 1, "{many} steps that pick several came up");
}

/// An app at a put-back of mine of three cards or more.
fn put_back_app(dir: &std::path::Path) -> App {
    let mut app = board_app(dir, First::Me, 1);
    let session = put_back_session(&app);
    play_mut(&mut app).session = session;
    play_mut(&mut app).dirty = true;
    app.update();
    app
}

/// The put-back row, left to right: each card's box and uid.
fn put_back_row(app: &mut App) -> Vec<(Entity, Uid)> {
    let mut q = app.world_mut().query::<(Entity, &PutBackCard)>();
    let mut cards: Vec<(Entity, Uid)> = q.iter(app.world()).map(|(e, c)| (e, c.0)).collect();
    cards.sort_by_key(|&(e, _)| child_index(app, parent(app, e)));
    cards
}

fn uids(row: &[(Entity, Uid)]) -> Vec<Uid> {
    row.iter().map(|&(_, u)| u).collect()
}

/// Ends a drag of the put-back card `dragged` at the place of `onto`, as the drag sends it when
/// let go (ruling R35; the live reorder itself is laid out, in `layout.rs`).
fn drop_on(app: &mut App, dragged: Entity, onto: Entity) {
    let card = |e: Entity| {
        app.world()
            .get::<PutBackCard>(e)
            .expect("a put-back card")
            .0
    };
    let command = UiCommand::DropPutBack {
        serial: serial(app),
        dragged: card(dragged),
        onto: card(onto),
    };
    send(app, command);
    app.update();
}

/// Ruling R22: a card moved to another's place takes it, after it when moved right and before
/// it when moved left. The row starts in the engine's order, and the game doesn't move.
#[test]
fn dragging_reorders_the_put_back_row() {
    let dir = TempDir::new("ui-drag");
    let mut app = put_back_app(&dir.0);
    let now = serial(&app);
    let engine: Vec<Uid> = play(&app)
        .session
        .board(false)
        .arrange
        .expect("a put-back")
        .cards
        .iter()
        .filter_map(|c| c.uid)
        .collect();
    let row = put_back_row(&mut app);
    assert_eq!(uids(&row), engine, "the row starts in the engine's order");

    drop_on(&mut app, row[0].0, row[2].0);
    let mut want = vec![engine[1], engine[2], engine[0]];
    want.extend(&engine[3..]);
    assert_eq!(
        uids(&put_back_row(&mut app)),
        want,
        "moved right, after the card"
    );

    let row = put_back_row(&mut app);
    let last = row.len() - 1;
    drop_on(&mut app, row[last].0, row[0].0);
    let mut moved = vec![want[last]];
    moved.extend(&want[..last]);
    assert_eq!(
        uids(&put_back_row(&mut app)),
        moved,
        "moved left, before the card"
    );
    assert_eq!(serial(&app), now, "dragging plays nothing");
}

/// The one button under the row sends the whole order, and my deck ends that way.
#[test]
fn put_on_bottom_sends_the_order() {
    let dir = TempDir::new("ui-put-back");
    let mut app = put_back_app(&dir.0);
    let view = play(&app).session.board(false).arrange.expect("a put-back");
    let row = put_back_row(&mut app);
    drop_on(&mut app, row[0].0, row[row.len() - 1].0);
    let order = uids(&put_back_row(&mut app));
    let mut want = uids(&row)[1..].to_vec();
    want.push(row[0].1);
    assert_eq!(order, want);

    let button = one::<PutBackButton>(&mut app);
    let label = if view.to_bottom {
        "Put on bottom"
    } else {
        "Put on top"
    };
    assert_eq!(texts_under(&mut app, button), vec![label.to_owned()]);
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
        &deck[deck.len() - order.len()..]
    } else {
        &deck[..order.len()]
    };
    assert_eq!(
        placed, order,
        "my deck, top to bottom, ends in the dragged order"
    );
}

/// A card drawn twice, like the card resolving that is also on a mat, opens one menu.
#[test]
fn a_card_drawn_twice_opens_one_menu() {
    let dir = TempDir::new("ui-twice");
    let mut app = board_app(&dir.0, First::Me, 1);
    let db = app.world().resource::<optcg_app::Library>().db.clone();
    let on_a_mat = |board: &Board, uid| {
        [&board.me, &board.opp].into_iter().any(|side| {
            std::iter::once(&side.leader)
                .chain(&side.characters)
                .chain(&side.stage)
                .any(|b| b.uid == Some(uid))
        })
    };
    let (session, resolving) = (1..100)
        .find_map(|seed| {
            let setup = setup(&app, First::Me, seed);
            let mut s =
                optcg_play::session::Session::start(db.clone(), &setup, 0).expect("it starts");
            let mut rng = Rng::new(seed);
            for _ in 0..1_500 {
                let board = s.board(false);
                if let Some(uid) = board.resolving.as_ref().and_then(|b| b.uid)
                    && on_a_mat(&board, uid)
                {
                    return Some((s, uid));
                }
                match s.waiting() {
                    Waiting::Me => {
                        let n = u32::try_from(s.options().len()).expect("few options");
                        let pick = rng.below(n) as usize;
                        s.choose(s.serial(), pick).expect("an offered option plays");
                    }
                    Waiting::Bot => {
                        s.bot_move();
                    }
                    Waiting::Over(_) => return None,
                }
            }
            None
        })
        .expect("a card resolves while it is on a mat");
    play_mut(&mut app).session = session;
    play_mut(&mut app).dirty = true;
    app.update();
    let mut q = app.world_mut().query::<&CardNode>();
    let drawn = q
        .iter(app.world())
        .filter(|c| c.uid == Some(resolving))
        .count();
    assert_eq!(drawn, 2, "it is drawn on its mat, and in the prompt");
    send(&mut app, UiCommand::Select(resolving));
    app.update();
    assert_eq!(menus(&mut app), vec![resolving], "one menu opens");
}

/// Nothing visible under `root`: no text, card, picture, fill or border.
fn shows_nothing(app: &mut App, root: Entity) -> bool {
    let mut q = app.world_mut().query::<(
        Entity,
        Has<Text>,
        Has<CardNode>,
        Has<ImageNode>,
        &BackgroundColor,
        &Node,
    )>();
    let found: Vec<Entity> = q
        .iter(app.world())
        .filter(|&(_, text, card, image, fill, node)| {
            text || card || image || fill.0.alpha() > 0.0 || node.border != Node::default().border
        })
        .map(|(e, ..)| e)
        .collect();
    !found.into_iter().any(|e| under(app, e, root))
}

/// Ruling R23: the zones have no outline and no name, so the cards sit on the plain mat. An empty
/// zone shows nothing, except that the Deck, Trash and DON!! deck piles show their counts, even
/// at 0.
#[test]
fn zones_have_no_boxes_or_names() {
    const NAMES: [&str; 8] = [
        "Characters",
        "Life",
        "Leader",
        "Stage",
        "Deck",
        "DON!! deck",
        "Cost area",
        "Trash",
    ];
    let dir = TempDir::new("ui-no-boxes");
    let mut app = board_app(&dir.0, First::Me, 1);
    let mut rng = Rng::new(7);
    let (mut empty, mut zero_don_decks) = (0, 0);
    for _ in 0..1_000 {
        if serial(&app) >= 150 || matches!(play(&app).session.waiting(), Waiting::Over(_)) {
            break;
        }
        let board = play(&app).session.board(false);
        let mut q = app.world_mut().query::<(Entity, &Zone, &Node)>();
        let zones: Vec<(Entity, Zone, UiRect)> = q
            .iter(app.world())
            .map(|(e, z, n)| (e, *z, n.border))
            .collect();
        assert_eq!(zones.len(), 16, "the zones are still there, unseen");
        for (zone, z, border) in zones {
            let at = format!("{:?} {:?} at move {}", z.whose, z.name, serial(&app));
            assert_eq!(border, Node::default().border, "{at}: no outline");
            let texts = texts_under(&mut app, zone);
            for name in NAMES {
                assert!(!texts.contains(&name.to_owned()), "{at}: no name");
            }
            let side = match z.whose {
                Whose::Mine => &board.me,
                Whose::Bots => &board.opp,
            };
            let count = |n: usize| texts.contains(&n.to_string());
            let is_empty = match z.name {
                ZoneName::Stage => side.stage.is_empty(),
                ZoneName::Characters => side.characters.is_empty(),
                ZoneName::Life => side.life_count == 0,
                _ => false,
            };
            if is_empty {
                assert!(shows_nothing(&mut app, zone), "{at}: empty shows nothing");
                empty += 1;
            }
            match z.name {
                ZoneName::Deck => assert!(count(side.deck_count.into()), "{at}: {texts:?}"),
                ZoneName::DonDeck => {
                    assert!(count(side.don_deck.into()), "{at}: {texts:?}");
                    zero_don_decks += usize::from(side.don_deck == 0);
                }
                ZoneName::Trash => assert!(count(side.trash.len()), "{at}: {texts:?}"),
                _ => {}
            }
        }
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
        app.update();
    }
    assert!(empty > 0, "an empty zone came up");
    assert!(zero_don_decks > 0, "an empty DON!! deck came up");
}

/// The statuses a box shows, in symbol order.
fn statuses_of(b: &CardBox) -> Vec<Status> {
    [
        (b.cant_attack, Status::CantAttack),
        (b.silenced, Status::Negated),
        (b.blocker, Status::Blocker),
    ]
    .into_iter()
    .filter_map(|(on, s)| on.then_some(s))
    .collect()
}

/// What Zach reads about each symbol, in a menu and in the Card section.
fn meaning(s: Status) -> &'static str {
    match s {
        Status::CantAttack => "Can't attack: an effect stops this card attacking.",
        Status::Negated => "Effects negated: this card's effects don't work.",
        Status::Blocker => "Blocker: this card can block an attack.",
    }
}

/// Ruling R26: each card box shows one symbol per fact the board gives it, drawn on the card,
/// and nothing else carries a symbol: not the bot's hand, not a face-down card. The card's menu
/// and its Card section say what each symbol on it means.
#[test]
fn status_symbols_are_drawn_on_cards() {
    let dir = TempDir::new("ui-symbols");
    let mut seen: BTreeSet<Status> = BTreeSet::new();
    let mut explained: BTreeSet<Status> = BTreeSet::new();
    for seed in 2..12 {
        if explained.len() == 3 {
            break;
        }
        let mut app = board_app(&dir.0, First::Me, seed);
        symbols_in_one_game(&mut app, seed, &mut seen, &mut explained);
    }
    assert_eq!(seen.len(), 3, "every symbol came up: {seen:?}");
    assert_eq!(
        explained.len(),
        3,
        "every symbol was explained: {explained:?}"
    );
}

/// Checks every position of one game until it ends or every symbol is explained.
fn symbols_in_one_game(
    app: &mut App,
    seed: u64,
    seen: &mut BTreeSet<Status>,
    explained: &mut BTreeSet<Status>,
) {
    let mut rng = Rng::new(seed);
    for _ in 0..3_000 {
        if matches!(play(app).session.waiting(), Waiting::Over(_)) || explained.len() == 3 {
            return;
        }
        let board = play(app).session.board(false);
        let at = format!("seed {seed} move {}", serial(app));
        let mut q = app.world_mut().query::<(Entity, &CardNode)>();
        let cards: Vec<(Entity, Option<Uid>)> =
            q.iter(app.world()).map(|(e, c)| (e, c.uid)).collect();
        let mut q = app.world_mut().query::<(Entity, &StatusBadge)>();
        let badges: Vec<(Entity, Status)> = q.iter(app.world()).map(|(e, b)| (e, b.0)).collect();
        let mut drawn = 0;
        let mut to_explain: Vec<(Uid, Vec<Status>)> = Vec::new();
        for (card, uid) in cards {
            let want = uid
                .and_then(|u| board.find(u))
                .map(statuses_of)
                .unwrap_or_default();
            let slot = parent(app, card);
            let mut on: Vec<Status> = badges
                .iter()
                .filter(|(b, _)| under(app, *b, slot))
                .map(|&(_, s)| s)
                .collect();
            on.sort();
            assert_eq!(on, want, "{at}: card {uid:?}");
            drawn += want.len();
            seen.extend(want.iter().copied());
            if let Some(u) = uid
                && want.iter().any(|s| !explained.contains(s))
            {
                to_explain.push((u, want));
            }
        }
        assert_eq!(badges.len(), drawn, "{at}: no symbol off a card");
        for (uid, want) in to_explain {
            let card = board.find(uid).expect("drawn").card;
            send(app, UiCommand::Select(uid));
            send(
                app,
                UiCommand::Hover(Some(Pointed {
                    card,
                    uid: Some(uid),
                })),
            );
            app.update();
            let menu = one::<CardMenu>(app);
            let section = one::<CardSection>(app);
            let (in_menu, in_section) = (texts_under(app, menu), texts_under(app, section));
            for s in &want {
                let words = meaning(*s).to_owned();
                assert!(
                    in_menu.contains(&words),
                    "{at}: the menu says {words:?}: {in_menu:?}"
                );
                assert!(
                    in_section.contains(&words),
                    "{at}: the Card section says {words:?}: {in_section:?}"
                );
                explained.insert(*s);
            }
            send(app, UiCommand::Deselect);
            app.update();
        }
        if play(app).session.waiting() == Waiting::Bot {
            send(app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(app, &mut rng);
        }
        app.update();
    }
}

/// Ruling R27: a card's menu shows a count picker in place of its "Give 1 DON!!" button. − and +
/// set the count from 1 to my active DON!!, and the picker's one button gives that many.
#[test]
fn the_don_picker_gives_the_chosen_count() {
    let dir = TempDir::new("ui-don-picker");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(3);
    let leader = play(&app)
        .session
        .board(false)
        .me
        .leader
        .uid
        .expect("a uid");
    for _ in 0..2_000 {
        let board = play(&app).session.board(false);
        let offered = play(&app)
            .session
            .options()
            .iter()
            .any(|o| o.action == Action::AttachDon(leader));
        if offered && board.me.don_active >= 4 {
            break;
        }
        assert!(!matches!(play(&app).session.waiting(), Waiting::Over(_)));
        if play(&app).session.waiting() == Waiting::Bot {
            send(&mut app, UiCommand::NextBotMove);
            app.update();
        } else {
            update_choosing(&mut app, &mut rng);
        }
    }
    let before = play(&app).session.board(false);
    let active = before.me.don_active;
    assert!(active >= 4, "a decision of mine with DON!! to give");
    send(&mut app, UiCommand::Select(leader));
    app.update();
    let picker = one::<DonPicker>(&mut app);
    let menu = one::<CardMenu>(&mut app);
    assert!(
        under(&app, picker, menu),
        "the picker is in the Leader's menu"
    );
    let count = |app: &App| app.world().get::<DonPicker>(picker).expect("picker").count;
    assert_eq!(
        (
            count(&app),
            app.world().get::<DonPicker>(picker).unwrap().max
        ),
        (1, active)
    );
    let give = one::<DonGive>(&mut app);
    assert!(texts_under(&mut app, give).contains(&"Give 1 DON!!".to_owned()));
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let plain: Vec<usize> = q
        .iter(app.world())
        .filter(|(e, _)| under(&app, *e, menu))
        .map(|(_, b)| b.index)
        .collect();
    let give_index = app.world().get::<DonGive>(give).expect("give").index;
    assert!(!plain.contains(&give_index), "no second button for it");

    let (minus, plus) = (one::<DonMinus>(&mut app), one::<DonPlus>(&mut app));
    activate(&mut app, minus);
    assert_eq!(count(&app), 1, "not below 1");
    for _ in 0..usize::from(active) + 2 {
        activate(&mut app, plus);
    }
    assert_eq!(count(&app), active, "not above my active DON!!");
    for _ in 3..active {
        activate(&mut app, minus);
    }
    assert_eq!(count(&app), 3);
    let texts = texts_under(&mut app, picker);
    assert!(texts.contains(&"3".to_owned()), "{texts:?}");
    assert!(texts.contains(&"Give 3 DON!!".to_owned()), "{texts:?}");

    let now = serial(&app);
    activate(&mut app, give);
    let after = play(&app).session.board(false);
    assert_eq!(after.me.leader.don, before.me.leader.don + 3);
    assert_eq!(after.me.don_active, active - 3);
    assert_eq!(serial(&app), now + 3, "three recorded moves");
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
    app.update();
}

fn outline(app: &mut App, uid: Uid) -> Color {
    let card = card_entity(app, uid);
    app.world().get::<Outline>(card).expect("an outline").color
}

/// Ruling R39: in a step that picks two cards, a click on a card selects it (highlighted, no
/// menu), a click on a third does nothing, and the one button sends both.
#[test]
fn several_picks_are_selected_then_sent() {
    use optcg_app::style::{ACTIONABLE, PICKED};
    let dir = TempDir::new("ui-many");
    let mut app = board_app(&dir.0, First::Me, 1);
    alvida_trashes_two(&mut app);
    let board = play(&app).session.board(false);
    let many = board.many.clone().expect("a step that picks two");
    let (a, b, c) = (many.cards[0], many.cards[1], many.cards[2]);
    for card in [a, b, c] {
        assert_eq!(
            outline(&mut app, card),
            ACTIONABLE,
            "card {card} can be selected"
        );
    }
    let send = one::<SendPicks>(&mut app);
    assert_eq!(
        texts_under(&mut app, send),
        vec!["Trash 2 cards".to_owned()]
    );
    let now = serial(&app);
    activate(&mut app, send);
    assert_eq!(serial(&app), now, "nothing selected, nothing sent");

    for card in [a, b] {
        let e = card_entity(&mut app, card);
        activate(&mut app, e);
        assert!(
            menus(&mut app).is_empty(),
            "a click selects, it opens no menu"
        );
        assert_eq!(
            outline(&mut app, card),
            PICKED,
            "card {card} is highlighted"
        );
    }
    assert_ne!(PICKED, ACTIONABLE);
    assert_ne!(PICKED, optcg_app::style::POINTED);
    assert_ne!(
        outline(&mut app, c),
        ACTIONABLE,
        "a third card can't be selected now"
    );
    let prompt = one::<CenterPrompt>(&mut app);
    let said = texts_under(&mut app, prompt);
    assert!(
        said.iter().any(|t| t.contains("the most")),
        "the hint says no more can be selected: {said:?}"
    );
    let e = card_entity(&mut app, c);
    activate(&mut app, e);
    assert_ne!(outline(&mut app, c), PICKED, "a third click does nothing");
    for card in [a, b] {
        assert_eq!(
            outline(&mut app, card),
            PICKED,
            "card {card} stays selected"
        );
    }

    let trash = board.me.trash.len();
    let send = one::<SendPicks>(&mut app);
    activate(&mut app, send);
    assert_eq!(serial(&app), now + 2, "two recorded moves");
    let after = play(&app).session.board(false);
    assert_eq!(
        after.me.trash.len(),
        trash + 2,
        "both cards are in my trash"
    );
    assert!(
        after
            .me
            .hand
            .iter()
            .all(|h| h.uid != Some(a) && h.uid != Some(b)),
        "neither is in my hand"
    );
    assert_eq!(count::<SendPicks>(&mut app), 0, "the step is over");
}
