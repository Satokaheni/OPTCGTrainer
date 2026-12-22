//! The board's UI tree without a window: what `rebuild_board` spawns from `Play`, counted against
//! the `Board` it draws.

mod common;

use std::collections::BTreeSet;

use bevy::prelude::*;
use common::*;
use optcg_app::{
    AttachedDon, Banner, BoardPlugin, BoardRoot, BotSpeed, HiddenLists, LogButton, SidePanel,
    SpotArea, ToolsButton, ToolsPanel, TurnChip, CardBack, MoveSpot, CardNode, CardReader,
    CostDon, DeckPile, DonDeckPile, DonGive, DonMinus, DonPicker, DonPlus, EndTurnButton, Faded,
    FlagDialog, KnownCard, LifeCard, LogLineNode, LogList, LogSection, Mat, MyHand, OptionButton,
    ConfirmButton, Filled, FlowLine, HideButton, NoneButton, PopUpBar, PopUpCards, PopUpTitle, PopUpWindow, StepsLine,
    Window, UseTrigger, DontUseTrigger, BannerCard, TrashPile,
    Pointed, PlayerLabel, PromptButtons, PutBackButton, PutBackCard, RightMargin, SendPicks, Status,
    StatusBadge, TuckedDon, UiCommand, Whose, Zone, ZoneName, keys,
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
/// latest card, and the tray shows only while I decide (ruling R31). While a pop-up window is up
/// (rulings R59 and R60) its source and cards are drawn and the tray isn't, since the window holds
/// its cards.
fn drawn_boxes(board: &Board) -> usize {
    let tray = board.tray.as_ref().map_or(0, |t| t.cards.len());
    let tray_not_drawn = if board.my_decision && board.popup.is_none() { 0 } else { tray };
    let own_trash = |b: &Board| b.me.trash.len() + b.opp.trash.len();
    board.boxes().count() - own_trash(board)
        + usize::from(!board.me.trash.is_empty())
        + usize::from(!board.opp.trash.is_empty())
        - tray_not_drawn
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
    open_log(&mut app);
    let log = play(&app).session.log().to_vec();
    let simple = collapse_repeats(simple_log(visible_log(&log, false))).len();
    let full = visible_log(&log, false).len();
    assert!(simple < full);
    assert!(play(&app).simple_log, "the log starts Simple");
    assert_eq!(count::<LogLineNode>(&mut app), simple);
    open_tools(&mut app);
    click(&mut app, "Log: Simple");
    assert_eq!(count::<LogLineNode>(&mut app), full);
    click(&mut app, "Log: Full");
    assert_eq!(count::<LogLineNode>(&mut app), simple);
}

/// A redraw (ten in a row here) leaves the log section alone: the same entity, the same scroll.
#[test]
fn the_log_keeps_its_scroll_across_redraws() {
    let dir = TempDir::new("ui-log-keep");
    let mut app = board_app(&dir.0, First::Me, 5);
    play_to(&mut app, 30, &mut Rng::new(3));
    open_log(&mut app);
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
    open_log(&mut app);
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

/// Clicks go through the widgets' own `Activate`: a card with no moves opens large and Esc closes
/// it, a button in the center prompt plays its move, and a card with moves opens its menu (a
/// second click closes it, and so does Esc).
#[test]
fn clicks_select_cards_and_play_options() {
    let dir = TempDir::new("ui-clicks");
    let mut app = board_app(&dir.0, First::Me, 5);
    with_escape(&mut app);
    let leader = play(&app)
        .session
        .board(false)
        .me
        .leader
        .uid
        .expect("my Leader has a uid");
    let card = card_entity(&mut app, leader);
    activate(&mut app, card);
    assert_eq!(play(&app).selected, None, "the mulligan gives it no menu");
    assert!(spots(&mut app).is_empty());
    assert_eq!(play(&app).reading.and_then(|p| p.uid), Some(leader));
    press_escape(&mut app);
    assert_eq!(play(&app).reading, None, "Esc closes it");

    // The mulligan's choices name no card: their buttons are in the banner.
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

    let uid = to_a_card_with_moves(&mut app, &mut Rng::new(3));
    let card = card_entity(&mut app, uid);
    activate(&mut app, card);
    assert_eq!(play(&app).selected, Some(uid));
    assert_eq!(spots(&mut app), vec![uid], "its menu is open");
    let card = card_entity(&mut app, uid);
    activate(&mut app, card);
    assert_eq!(play(&app).selected, None, "a second click closes it");
    assert!(spots(&mut app).is_empty());

    send(&mut app, UiCommand::Select(uid));
    app.update();
    press_escape(&mut app);
    assert_eq!(play(&app).selected, None, "Esc closes it");
    assert!(spots(&mut app).is_empty());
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
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    // Released, so the next press counts as a new one.
    keys.release(KeyCode::Escape);
    keys.clear();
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
fn spots(app: &mut App) -> Vec<Uid> {
    let mut q = app.world_mut().query::<&MoveSpot>();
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
    open_tools(&mut app);
    play_mut(&mut app).speed = BotSpeed::Fast;
    click(&mut app, "Flag this moment");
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
        assert_eq!(count::<ToolsPanel>(&mut app), 1, "the menu stays open");
        click(&mut app, "Flag this moment");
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
    open_log(&mut app);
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

/// Every text in the tree.
fn texts(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query::<&Text>();
    q.iter(app.world()).map(|t| t.0.clone()).collect()
}

/// Review Focus 1: a bot hand card selected and read with show-everything on is forgotten when it
/// goes off (layer 1), and a stale reading or selection of a card the board doesn't show is never
/// drawn (layer 2).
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
    open_tools(&mut app);
    click(&mut app, "Show everything");
    let (uid, card) = (secret.uid.expect("a uid with show-everything"), secret.card);
    let name = secret.name.clone();

    let pointed = Pointed {
        card,
        uid: Some(uid),
    };
    send(&mut app, UiCommand::Read(pointed));
    send(&mut app, UiCommand::Select(uid));
    app.update();
    let shown = one::<CardReader>(&mut app);
    assert_eq!(
        app.world().get::<CardReader>(shown).map(|r| r.card),
        Some(card),
        "read while show-everything is on"
    );

    click(&mut app, "Show everything");
    assert_eq!(play(&app).reading, None, "the reading is forgotten");
    assert_eq!(play(&app).selected, None, "the selection is forgotten");
    assert_eq!(count::<CardReader>(&mut app), 0, "the reader lets it go");
    assert!(spots(&mut app).is_empty(), "no menu stays open");
    assert!(
        !texts(&mut app).iter().any(|t| t.contains(&name)),
        "{name} is nowhere"
    );

    // Layer 2 alone: stale values that name the hidden card are never drawn.
    play_mut(&mut app).reading = Some(pointed);
    play_mut(&mut app).selected = Some(uid);
    play_mut(&mut app).dirty = true;
    app.update();
    assert_eq!(
        count::<CardReader>(&mut app),
        0,
        "a stale reading isn't shown"
    );
    assert!(
        spots(&mut app).is_empty(),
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

/// End turn is always reachable: whenever it's offered, its button is the last thing in the right
/// margin (ruling R55), under the bot's hand and the moves spot, however many cards and moves
/// there are.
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
            assert!(
                app.world().get::<EndTurnButton>(button).is_some(),
                "the button is End turn's"
            );
            let margin = one::<RightMargin>(&mut app);
            let row = parent(&app, button);
            let lower = parent(&app, row);
            assert_eq!(
                parent(&app, lower),
                margin,
                "End turn is in the right margin at move {}",
                serial(&app)
            );
            let last_of = |app: &App, e: Entity| {
                app.world().get::<Children>(e).and_then(|c| c.iter().last())
            };
            assert_eq!(last_of(&app, lower), Some(row), "at the end of the margin's lower half");
            assert_eq!(last_of(&app, margin), Some(lower), "at its end");
            let area = one::<SpotArea>(&mut app);
            assert_eq!(parent(&app, area), lower, "under the spot's area");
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

/// The wheel over the log scrolls the log, and stops at its ends.
#[test]
fn the_wheel_scrolls_the_log() {
    let dir = TempDir::new("ui-wheel");
    let mut app = board_app_with(&dir.0, First::Me, 5, |app| {
        app.add_plugins(bevy::ui_widgets::ScrollAreaPlugin);
        // A pointer event's way up reads `Window`, which has no id without a window plugin;
        // unregistered, the event would stop at the entity it was sent to.
        app.world_mut().register_component::<bevy::window::Window>();
    });
    play_to(&mut app, 30, &mut Rng::new(3));
    open_log(&mut app);
    let log = one::<LogList>(&mut app);
    set_log_scroll(&mut app, false, 0.0);
    // Layout doesn't run without a window, so the size is set by hand: the log is 400 px taller
    // than its own height.
    sized(
        &mut app,
        log,
        Vec2::new(300.0, 200.0),
        Vec2::new(300.0, 600.0),
    );
    let line = app
        .world()
        .get::<Children>(log)
        .and_then(|c| c.iter().next())
        .expect("a log line");

    wheel(&mut app, line, -100.0);
    assert_eq!(scroll_y(&app, log), 100.0);
    wheel(&mut app, line, -1000.0);
    assert_eq!(scroll_y(&app, log), 400.0, "the log stops at its end");
    wheel(&mut app, line, 100.0);
    assert_eq!(scroll_y(&app, log), 300.0);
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

/// Opens the tools menu with a click on its button.
fn open_tools(app: &mut App) {
    let button = one::<ToolsButton>(app);
    activate(app, button);
    assert_eq!(count::<ToolsPanel>(app), 1, "the button opens the tools menu");
}

/// Opens the Log with a click on its button.
fn open_log(app: &mut App) {
    let button = one::<LogButton>(app);
    activate(app, button);
    assert_eq!(count::<LogSection>(app), 1, "the button opens the Log");
}

/// Task 4 (ruling R57): the table has no top bar. Every tool is in the tools menu, which a button
/// at the top left opens and closes, in this order.
#[test]
fn the_tools_menu_holds_every_tool() {
    let dir = TempDir::new("ui-tools");
    let mut app = board_app(&dir.0, First::Me, 5);
    // No top bar: no tool is on the table, and the status line is in the banner alone.
    assert_eq!(count::<ToolsPanel>(&mut app), 0, "the menu starts closed");
    let speed = format!("Bot speed: {}", play(&app).speed.label());
    let tools = [
        "Show everything",
        "Play my only-choice moves",
        speed.as_str(),
        "Log: Simple",
        "Flag this moment",
        "Concede",
        "New game",
    ];
    for label in tools {
        assert!(
            button_labelled(&mut app, label).is_none(),
            "{label} is not on the table while the menu is closed"
        );
    }
    let status = play(&app).session.board(false).status;
    let banner = one::<Banner>(&mut app);
    let said: Vec<Entity> = {
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        q.iter(app.world())
            .filter(|(_, t)| t.0 == status)
            .map(|(e, _)| e)
            .collect()
    };
    assert_eq!(said.len(), 1, "the status line is drawn once: {said:?}");
    assert!(under(&app, said[0], banner), "and it is in the banner");

    open_tools(&mut app);
    let panel = one::<ToolsPanel>(&mut app);
    let labels: Vec<String> = buttons_under(&app, panel)
        .into_iter()
        .map(|(_, label)| label)
        .collect();
    assert_eq!(labels, tools, "every tool, in order");

    click(&mut app, "Show everything");
    let on = button_labelled(&mut app, "Show everything").expect("the switch");
    assert_eq!(
        app.world().get::<optcg_app::style::Look>(on),
        Some(&optcg_app::style::Look::Chosen),
        "a switch that is on looks chosen"
    );
    assert_eq!(count::<ToolsPanel>(&mut app), 1, "a tool leaves the menu open");

    let button = one::<ToolsButton>(&mut app);
    activate(&mut app, button);
    assert_eq!(count::<ToolsPanel>(&mut app), 0, "the button closes it again");
}

/// The chip beside the tools button names the turn: "Turn 3 · Your turn".
#[test]
fn the_turn_chip_names_the_turn() {
    let dir = TempDir::new("ui-chip");
    let mut app = board_app(&dir.0, First::Me, 5);
    let mut rng = Rng::new(3);
    for to in [0, 25, 60] {
        play_to(&mut app, to, &mut rng);
        let board = play(&app).session.board(false);
        let words = format!(
            "Turn {} · {}",
            board.turn,
            if board.my_turn { "Your turn" } else { "The bot's turn" }
        );
        let chip = one::<TurnChip>(&mut app);
        assert_eq!(texts_under(&mut app, chip), [words], "at move {}", serial(&app));
    }
}

/// Ruling R57: the Log starts closed. A button at the top right of the right margin opens it in
/// the side panel, and the same button closes it.
#[test]
fn the_log_button_opens_and_closes_the_log() {
    let dir = TempDir::new("ui-log-button");
    let mut app = board_app(&dir.0, First::Me, 5);
    play_to(&mut app, 20, &mut Rng::new(3));
    assert_eq!(count::<LogSection>(&mut app), 0, "no Log at the start");
    assert_eq!(count::<SidePanel>(&mut app), 0, "and no side panel");
    let button = one::<LogButton>(&mut app);
    activate(&mut app, button);
    let (section, panel) = (one::<LogSection>(&mut app), one::<SidePanel>(&mut app));
    assert!(under(&app, section, panel), "the Log is in the side panel");
    assert!(count::<LogLineNode>(&mut app) > 0, "and shows the game's lines");
    let button = one::<LogButton>(&mut app);
    activate(&mut app, button);
    assert_eq!(count::<LogSection>(&mut app), 0, "the button closes the Log");
    assert_eq!(count::<SidePanel>(&mut app), 0, "and the side panel with it");
}

/// Ruling R57: Show everything's lists of hidden cards show in the side panel, with the Log
/// closed too, and go with Show everything. With the Log open as well, the lists are over it.
#[test]
fn show_everything_opens_the_hidden_lists() {
    let dir = TempDir::new("ui-hidden-lists");
    let mut app = board_app(&dir.0, First::Me, 5);
    assert_eq!(count::<HiddenLists>(&mut app), 0, "no lists at the start");
    send(&mut app, UiCommand::ToggleShowAll);
    app.update();
    let (panel, lists) = (one::<SidePanel>(&mut app), one::<HiddenLists>(&mut app));
    assert!(under(&app, lists, panel), "the lists are in the side panel");
    assert_eq!(count::<LogSection>(&mut app), 0, "with the Log closed, only them");
    let kids = app.world().get::<Children>(panel).expect("a panel with parts");
    assert_eq!(kids.iter().collect::<Vec<_>>(), [lists], "the panel holds only the lists");

    open_log(&mut app);
    let section = one::<LogSection>(&mut app);
    let kids: Vec<Entity> = app.world().get::<Children>(panel).expect("parts").iter().collect();
    assert_eq!(
        kids,
        [lists, section],
        "the lists are over the Log, and the panel is the same one"
    );

    send(&mut app, UiCommand::ToggleShowAll);
    app.update();
    assert_eq!(count::<HiddenLists>(&mut app), 0, "the lists go with Show everything");
    assert_eq!(one::<SidePanel>(&mut app), panel, "the Log keeps its panel");
    assert_eq!(one::<LogSection>(&mut app), section, "and itself");

    let button = one::<LogButton>(&mut app);
    activate(&mut app, button);
    assert_eq!(count::<SidePanel>(&mut app), 0, "closed, nothing is left to show");
}

/// Concede takes two clicks: the first only arms it, and any other command disarms it.
#[test]
fn concede_takes_two_clicks() {
    let dir = TempDir::new("ui-concede");
    let mut app = board_app(&dir.0, First::Me, 5);
    let again = "Concede? Click again";
    let not_over = |app: &App| !matches!(play(app).session.waiting(), Waiting::Over(_));
    open_tools(&mut app);

    click(&mut app, "Concede");
    assert!(not_over(&app), "the first click only arms it");
    assert!(button_labelled(&mut app, again).is_some(), "it asks again");

    click(&mut app, "Log: Simple");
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
    open_tools(&mut app);
    click(&mut app, "Flag this moment");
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

/// Ruling R72, as R56 amends it: a click on a card with moves fills the moves spot in the right
/// margin with the card's name, its options, Read card and then its why-not lines in muted text,
/// and no card carries a button or a menu; a click on a spot button plays it; a click elsewhere
/// and Esc empty the spot. A card with only reasons has no spot: it opens large, and the reader
/// says the reasons.
#[test]
fn a_click_on_a_card_with_moves_fills_the_spot() {
    let dir = TempDir::new("ui-spot");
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

    {
        let uid = with_options;
        let card = card_entity(&mut app, uid);
        activate(&mut app, card);
        assert_eq!(spots(&mut app), vec![uid]);
        let menu = one::<MoveSpot>(&mut app);
        let margin = one::<RightMargin>(&mut app);
        assert!(under(&app, menu, margin), "the spot is in the right margin");
        let mut q = app.world_mut().query_filtered::<
            Entity,
            Or<(With<OptionButton>, With<DonGive>, With<MoveSpot>)>,
        >();
        let carried: Vec<Entity> = q.iter(app.world()).collect();
        for e in carried {
            assert!(!under_a::<CardNode>(&mut app, e), "no card carries a button or a menu");
        }
        let name = play(&app).session.board(false).find(uid).expect("drawn").name.clone();
        assert!(texts_under(&mut app, menu).contains(&name), "the spot says whose moves they are");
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
        assert_eq!(held, want, "the spot holds the card's options");
        let why = play(&app).session.why_not(uid, false);
        let mut q = app.world_mut().query::<(Entity, &Text, &TextColor)>();
        let muted: Vec<String> = q
            .iter(app.world())
            .filter(|(e, _, c)| c.0 == optcg_app::style::MUTED && under(&app, *e, menu))
            .map(|(_, t, _)| t.0.clone())
            .collect();
        assert_eq!(muted, why, "then its why-not lines, muted");
    }

    // A card with no moves opens the reader, which says why it can't act.
    let card = card_entity(&mut app, why_only);
    activate(&mut app, card);
    assert!(spots(&mut app).is_empty(), "a card with no moves has no spot");
    let reader = one::<CardReader>(&mut app);
    let said = texts_under(&mut app, reader);
    for line in play(&app).session.why_not(why_only, false) {
        assert!(said.contains(&line), "the reader says {line:?}: {said:?}");
    }
    press_escape(&mut app);
    assert_eq!(count::<CardReader>(&mut app), 0);

    // Esc, a click elsewhere and a second click on the card each empty the spot.
    let card = card_entity(&mut app, with_options);
    activate(&mut app, card);
    press_escape(&mut app);
    assert!(spots(&mut app).is_empty(), "Esc empties it");
    let card = card_entity(&mut app, with_options);
    activate(&mut app, card);
    let hand = one::<MyHand>(&mut app);
    click_on(&mut app, hand);
    assert!(spots(&mut app).is_empty(), "a click elsewhere empties it");
    let card = card_entity(&mut app, with_options);
    activate(&mut app, card);
    let menu = one::<MoveSpot>(&mut app);
    click_on(&mut app, menu);
    assert_eq!(
        spots(&mut app),
        vec![with_options],
        "a click in the spot's frame keeps it"
    );
    let card = card_entity(&mut app, with_options);
    click_on(&mut app, card);
    assert_eq!(
        spots(&mut app),
        vec![with_options],
        "a click on the card is the card's own"
    );

    // A spot button plays its option. The DON!! picker's button is one too (ruling R27).
    let now = serial(&app);
    let menu = one::<MoveSpot>(&mut app);
    let mut q = app
        .world_mut()
        .query_filtered::<Entity, Or<(With<OptionButton>, With<DonGive>)>>();
    let all: Vec<Entity> = q.iter(app.world()).collect();
    let button = all
        .into_iter()
        .find(|&e| under(&app, e, menu))
        .expect("a button in the spot");
    activate(&mut app, button);
    assert_eq!(serial(&app), now + 1, "the spot's button played its option");
    assert!(spots(&mut app).is_empty(), "a move empties the spot");
}

/// Where an option's button is.
#[derive(Debug, PartialEq)]
enum Place {
    Prompt,
    /// The pop-up window's row of buttons (ruling R59).
    Window,
    EndTurn,
    /// The moves spot of this card.
    Spot(Uid),
    /// The DON!! picker in this card's spot.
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
                if let Some(spot) = w.get::<MoveSpot>(at) {
                    let place = if picker {
                        Place::Picker(spot.uid)
                    } else {
                        Place::Spot(spot.uid)
                    };
                    return (index, place);
                }
                if w.get::<CardNode>(at).is_some() {
                    panic!("option {index}'s button is on a card");
                }
                if w.get::<PromptButtons>(at).is_some() {
                    return (index, Place::Prompt);
                }
                if w.get::<PopUpWindow>(at).is_some() {
                    return (index, Place::Window);
                }
                if w.get::<EndTurnButton>(at).is_some() {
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

/// Checks my decision: every option has exactly one button, placed where R72 says: in the spot of
/// the card it names, the banner, the pop-up window or at End turn's place, and never two. Fills
/// the spot of each card drawn with a uid in turn. Returns how many buttons were in spots, and how
/// many of those play an Activate.
fn one_button_each(app: &mut App) -> (usize, usize) {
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
        assert_eq!(count::<MoveSpot>(app), 0, "{at}: nor a spot");
        return (0, 0);
    }
    assert_eq!(play(app).selected, None);
    assert_eq!(count::<MoveSpot>(app), 0, "{at}: the spot is empty while nothing is selected");
    // A step that picks several cards (ruling R39): each pick is reached by selecting its card,
    // which is drawn, and the step has its one send button. In the pop-up window (ruling R59) the
    // picks of its cards are reached by selecting a card and confirming, and None has its own
    // button.
    let board = play(app).session.board(false);
    let window = board.popup.as_ref();
    let many = board.many.clone();
    let in_window = |u: Uid| window.is_some_and(|p| p.cards.iter().any(|b| b.uid == Some(u)));
    let none = window.and_then(|p| p.take.as_ref()?.none);
    let picked_by_card: Vec<usize> = options
        .iter()
        .filter(|o| {
            o.card.is_some_and(|u| {
                (in_window(u) && matches!(o.action, Action::Pick(_)))
                    || many.as_ref().is_some_and(|m| m.cards.contains(&u))
            })
        })
        .map(|o| o.index)
        .collect();
    assert_eq!(
        count::<SendPicks>(app),
        usize::from(many.is_some() && window.is_none()),
        "{at}: a send button for a step that picks several, on the table"
    );
    assert_eq!(
        count::<ConfirmButton>(app),
        usize::from(window.is_some_and(|p| p.take.is_some())),
        "{at}: a confirm button for the window's cards"
    );
    assert_eq!(count::<NoneButton>(app), usize::from(none.is_some()), "{at}: None");
    if window.is_some_and(|p| p.take.is_some()) {
        // Each pick option of a window card is reached by that card, drawn in the window.
        let in_list: Vec<Uid> = window_cards(app).into_iter().map(|c| c.1).collect();
        for o in &options {
            if let (Action::Pick(_), Some(u)) = (o.action, o.card)
                && in_window(u)
            {
                assert!(in_list.contains(&u), "{at}: {}'s card is in the window's list", o.label);
            }
        }
    }
    let drawn: Vec<Uid> = card_nodes(app).into_iter().filter_map(|(u, _)| u).collect();
    for card in many.iter().flat_map(|m| &m.cards) {
        assert!(drawn.contains(card), "{at}: card {card} can be selected");
    }
    let mut placed = placed_buttons(app);
    let mut q = app.world_mut().query::<&CardNode>();
    let mut cards: Vec<Uid> = q.iter(app.world()).filter_map(|c| c.uid).collect();
    cards.sort();
    cards.dedup();
    let (mut in_spots, mut activates) = (0, 0);
    for &uid in &cards {
        send(app, UiCommand::Select(uid));
        app.update();
        assert!(count::<MoveSpot>(app) <= 1, "{at}: one spot at a time");
        for (index, place) in placed_buttons(app) {
            if let Place::Spot(_) | Place::Picker(_) = place {
                in_spots += 1;
                activates += usize::from(
                    options
                        .iter()
                        .any(|o| o.index == index && matches!(o.action, Action::Activate { .. })),
                );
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
        if none == Some(o.index) {
            assert!(here.is_empty(), "{at}: {} is the None button", o.label);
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
                "{at}: {}'s button is the DON!! picker in its spot",
                o.label
            );
        }
        let ok = match (here[0], o.card) {
            (Place::Picker(on), Some(uid)) => *on == uid,
            (Place::EndTurn, None) => o.label == "End turn",
            (Place::Prompt, None) => o.label != "End turn" && window.is_none(),
            (Place::Window, _) => window.is_some(),
            (Place::Prompt, Some(uid)) => !cards.contains(&uid),
            (Place::Spot(on), Some(uid)) => *on == uid,
            _ => false,
        };
        assert!(ok, "{at}: {} sits at {:?}", o.label, here[0]);
    }
    assert_eq!(
        placed.len() + picked_by_card.len() + usize::from(none.is_some()),
        options.len(),
        "{at}: no button for anything else"
    );
    (in_spots, activates)
}

/// Ruling R21, as R72 moves it, over a few hundred of my decisions in random games, both decks in
/// both seats.
#[test]
fn every_option_has_one_button() {
    let dir = TempDir::new("ui-one-button");
    let (mut decisions, mut in_spots, mut many, mut windows) = (0, 0, 0, 0);
    let mut with_activate = 0;
    let (mut triggers, mut put_backs, mut takes) = (0, 0, 0);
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
                let (spots, activates) = one_button_each(&mut app);
                in_spots += spots;
                with_activate += activates;
                many += usize::from(play(&app).session.board(false).many.is_some());
                windows += count::<PopUpWindow>(&mut app);
                let popup = play(&app).session.board(false).popup;
                takes += usize::from(popup.as_ref().is_some_and(|p| p.take.is_some()));
                let kind = popup.map(|p| p.kind);
                triggers += usize::from(kind == Some(optcg_play::popup::PopUpKind::Trigger));
                put_backs += usize::from(kind == Some(optcg_play::popup::PopUpKind::PutBack));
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
    assert!(in_spots >= 200, "{in_spots} buttons were in spots");
    assert!(
        with_activate > 0,
        "{with_activate} Activate buttons in a spot came up"
    );
    assert!(many >= 1, "{many} steps that pick several came up");
    assert!(windows >= 1, "{windows} pop-up windows came up");
    assert!(takes >= 1, "{takes} windows with cards to take came up");
    assert!(triggers >= 1, "{triggers} [Trigger] windows came up");
    assert!(put_backs >= 1, "{put_backs} put-back windows came up");
}

/// The card with this id in the card data.
fn card_idx(app: &App, id: &str) -> optcg_cards::CardIdx {
    app.world()
        .resource::<optcg_app::Library>()
        .db
        .idx(id)
        .expect("a card in the database")
}

/// The words on the buttons of the spot, top to bottom: the name, then each move, Read card last.
fn spot_words(app: &mut App) -> Vec<String> {
    fn walk(app: &App, at: Entity, out: &mut Vec<String>) {
        if let Some(text) = app.world().get::<Text>(at) {
            out.push(text.0.clone());
        }
        if let Some(kids) = app.world().get::<Children>(at) {
            for &kid in kids {
                walk(app, kid, out);
            }
        }
    }
    let spot = one::<MoveSpot>(app);
    let mut words = Vec::new();
    walk(app, spot, &mut words);
    words
}

/// Ruling R72: a card that one of my [Activate: Main] options names has an Activate button in its
/// spot, and no card carries one. The moves read in the spot's order: Play, Activate, Attack, Give
/// DON!!, then Read card; an Event in hand reads Play.
#[test]
fn the_spot_has_activate_for_the_cards_the_engine_offers() {
    use optcg_app::style::ACTIONABLE;
    let dir = TempDir::new("ui-activate");
    let mut app = board_app(&dir.0, First::Me, 1);
    activate_position(&mut app);
    let board = play(&app).session.board(false);
    let john = card_idx(&app, ACT_BY_RESTING);
    let event = card_idx(&app, MAIN_EVENT);
    let options = play(&app).session.options();
    let mine: Vec<&CardBox> = std::iter::once(&board.me.leader)
        .chain(&board.me.characters)
        .chain(&board.me.stage)
        .chain(&board.me.hand)
        .collect();
    let mut activations = 0;
    for b in mine {
        let uid = b.uid.expect("my cards have uids");
        let offered = options
            .iter()
            .filter(|o| o.card == Some(uid) && matches!(o.action, Action::Activate { .. }))
            .count();
        let box_ = card_entity(&mut app, uid);
        let outline = app.world().get::<Outline>(box_).map(|o| o.color);
        if !options.iter().any(|o| o.card == Some(uid)) {
            assert_ne!(outline, Some(ACTIONABLE), "{} has no moves and no green outline", b.name);
            continue;
        }
        assert_eq!(outline, Some(ACTIONABLE), "{} keeps its green outline", b.name);
        let e = card_entity(&mut app, uid);
        activate(&mut app, e);
        assert_eq!(spots(&mut app), vec![uid], "{}", b.name);
        let words = spot_words(&mut app);
        assert_eq!(words[0], b.name, "the name is first");
        assert!(words.contains(&"Read card".to_owned()), "Read card is in the spot: {words:?}");
        let said = |w: &str| words.iter().filter(|x| x.as_str() == w).count();
        if b.card == event {
            assert_eq!(said("Play"), 1, "an Event in hand reads Play: {words:?}");
            assert_eq!(said("Activate"), 0, "{words:?}");
        } else {
            assert_eq!(said("Activate"), offered, "{}: {words:?}", b.name);
        }
        let place = |w: &str| words.iter().position(|x| x == w);
        if let (Some(a), Some(g)) = (place("Activate"), place("Attack")) {
            assert!(a < g, "Activate comes before Attack: {words:?}");
        }
        let read = place("Read card").expect("Read card");
        for w in ["Play", "Activate", "Attack"] {
            if let Some(i) = place(w) {
                assert!(i < read, "{w} is above Read card: {words:?}");
            }
        }
        if let Some(i) = words.iter().position(|w| w.starts_with("Give ")) {
            assert!(place("Attack").is_none_or(|a| a < i), "Give DON!! is after Attack: {words:?}");
            assert!(i < read, "{words:?}");
        }
        if b.card != event {
            activations += offered;
        }
        send(&mut app, UiCommand::Deselect);
        app.update();
    }
    assert_eq!(activations, 4, "the Leader, both Luffys and Loguetown can be activated");
    let resting = board.me.characters.iter().find(|b| b.card == john).and_then(|b| b.uid);
    let resting = resting.expect("Captain John is on my mat");
    let e = card_entity(&mut app, resting);
    activate(&mut app, e);
    assert!(
        !spot_words(&mut app).contains(&"Activate".to_owned()),
        "none for the rested Captain John"
    );
    for b in &board.me.hand {
        let uid = b.uid.expect("my hand's uid");
        send(&mut app, UiCommand::Select(uid));
        app.update();
        assert!(count::<MoveSpot>(&mut app) <= 1);
    }
}

/// Ruling R72: the spot's Activate plays the activation, and the card leaving the table empties
/// the spot. Two activations of one card read Activate 1 and Activate 2.
#[test]
fn the_spots_activate_plays_the_activation() {
    let dir = TempDir::new("ui-activate-same");
    let mut app = board_app(&dir.0, First::Me, 1);
    activate_position(&mut app);
    let board = play(&app).session.board(false);
    let luffy = card_idx(&app, ACT_CHARACTER);
    let active = board
        .me
        .characters
        .iter()
        .find(|b| b.card == luffy && !b.rested)
        .expect("the active Luffy");
    let uid = active.uid.expect("a uid");
    let index = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| o.card == Some(uid) && matches!(o.action, Action::Activate { .. }))
        .expect("Luffy can be activated")
        .index;

    let e = card_entity(&mut app, uid);
    activate(&mut app, e);
    let spot = one::<MoveSpot>(&mut app);
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let items: Vec<(Entity, usize)> = q.iter(app.world()).map(|(e, o)| (e, o.index)).collect();
    let item = items
        .into_iter()
        .find(|&(e, i)| i == index && under(&app, e, spot))
        .expect("the activation's button is in the spot");
    assert_eq!(texts_under(&mut app, item.0), vec!["Activate".to_owned()]);
    let now = serial(&app);
    activate(&mut app, item.0);
    assert_eq!(serial(&app), now + 1, "the button played its option");
    assert!(spots(&mut app).is_empty(), "the Luffy is trashed, so the spot is empty");
    assert_eq!(play(&app).selected, None);
}

/// Ruling R72: the spot is empty on the bot's turn and in a window. A card selected when the
/// turn passes, or when a window opens, leaves nothing in the spot.
#[test]
fn the_spot_is_empty_on_the_bots_turn_and_in_a_window() {
    let dir = TempDir::new("ui-spot-none");
    let mut app = board_app(&dir.0, First::Me, 1);
    activate_position(&mut app);
    let leader = play(&app).session.board(false).me.leader.uid.expect("a uid");
    let e = card_entity(&mut app, leader);
    activate(&mut app, e);
    assert_eq!(spots(&mut app), vec![leader], "the position fills a spot");
    let end = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| o.action == Action::EndTurn)
        .expect("End turn");
    let now = serial(&app);
    send(&mut app, UiCommand::Choose { serial: now, index: end.index });
    updates(&mut app, 3);
    let mut bot_decisions = 0;
    for _ in 0..200 {
        if play(&app).session.waiting() != Waiting::Bot {
            break;
        }
        assert_eq!(count::<MoveSpot>(&mut app), 0, "move {}", serial(&app));
        bot_decisions += 1;
        send(&mut app, UiCommand::NextBotMove);
        updates(&mut app, 2);
    }
    assert!(bot_decisions > 0, "the bot decided at least once");
    assert_eq!(play(&app).selected, None, "the selection didn't wait for my next turn");
    assert_eq!(count::<MoveSpot>(&mut app), 0, "and the spot is empty there");

    let mut app = board_app(&dir.0, First::Me, 1);
    mr3_search(&mut app, 2, CROSS_GUILD_TOP);
    assert_eq!(count::<MoveSpot>(&mut app), 0, "none in a search window");
    // A stale selection in a window shows nothing: the window's cards are not selected to a spot.
    let uid = window_cards(&mut app).first().expect("a window card").1;
    send(&mut app, UiCommand::Select(uid));
    app.update();
    assert_eq!(count::<MoveSpot>(&mut app), 0, "a window card has no spot");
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

/// While I search, a card in the window I can't take is faded and one I can take isn't, and no
/// other card is faded (ruling R54).
#[test]
fn search_cards_i_cant_take_are_faded() {
    let dir = TempDir::new("ui-faded");
    let mut app = board_app(&dir.0, First::Me, 1);
    let session = search_session(&app);
    let popup = session.board(false).popup.expect("the search's window");
    play_mut(&mut app).session = session;
    play_mut(&mut app).dirty = true;
    app.update();

    let list = one::<PopUpCards>(&mut app);
    let mut q = app.world_mut().query::<(Entity, &CardNode, Has<Faded>)>();
    let drawn: Vec<(Entity, Option<Uid>, bool)> =
        q.iter(app.world()).map(|(e, c, f)| (e, c.uid, f)).collect();
    let mut cant_take = 0;
    for b in &popup.cards {
        let uid = b.uid.expect("a looked-at card has a uid");
        let faded: Vec<bool> = drawn
            .iter()
            .filter(|d| d.1 == Some(uid) && under(&app, d.0, list))
            .map(|d| d.2)
            .collect();
        assert_eq!(faded, [!b.actionable], "{} in the window", b.name);
        cant_take += usize::from(!b.actionable);
    }
    assert!(cant_take > 0, "a card I can't take came up");
    let all_faded = drawn.iter().filter(|d| d.2).count();
    assert_eq!(all_faded, cant_take, "only the window's cards I can't take are faded");
}

/// The put-back row in the pop-up window, left to right: each card's box and uid. Each card must
/// lie under the window's cards.
fn put_back_row(app: &mut App) -> Vec<(Entity, Uid)> {
    let list = one::<PopUpCards>(app);
    let mut q = app.world_mut().query::<(Entity, &PutBackCard)>();
    let mut cards: Vec<(Entity, Uid)> = q.iter(app.world()).map(|(e, c)| (e, c.0)).collect();
    for &(e, uid) in &cards {
        assert!(under(app, e, list), "put-back card {uid} lies in the window's cards");
    }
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

/// A card drawn twice, like the card resolving that is also on a mat, fills one spot.
#[test]
fn a_card_drawn_twice_fills_one_spot() {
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
                // Only a card with moves has a menu to open.
                if let Some(uid) = board
                    .resolving
                    .as_ref()
                    .filter(|b| b.actionable)
                    .and_then(|b| b.uid)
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
    assert_eq!(spots(&mut app), vec![resolving], "one spot fills");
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
        (b.cant_rest, Status::CantRest),
        (b.silenced, Status::Negated),
        (b.blocker, Status::Blocker),
    ]
    .into_iter()
    .filter_map(|(on, s)| on.then_some(s))
    .collect()
}

/// What Zach reads about each symbol, in a menu and in the reader.
fn meaning(s: Status) -> &'static str {
    match s {
        Status::CantAttack => "Can't attack: an effect stops this card attacking.",
        Status::CantRest => "Can't be rested: an effect stops this card being rested, so it can't attack or block and no effect can rest it.",
        Status::Negated => "Effects negated: this card's effects don't work.",
        Status::Blocker => "Blocker: this card can block an attack.",
    }
}

/// Ruling R26: each card box shows one symbol per fact the board gives it, drawn on the card,
/// and nothing else carries a symbol: not the bot's hand, not a face-down card. The card's menu
/// and the reader say what each symbol on it means.
#[test]
fn status_symbols_are_drawn_on_cards() {
    let dir = TempDir::new("ui-symbols");
    let mut seen: BTreeSet<Status> = BTreeSet::new();
    // What the reader explained, and, on its own, what the menu of a card with moves explained.
    let mut explained: BTreeSet<Status> = BTreeSet::new();
    let mut in_menus: BTreeSet<Status> = BTreeSet::new();
    for seed in 2..12 {
        if explained.is_superset(&walked_symbols()) && in_menus == menu_symbols() {
            break;
        }
        let mut app = board_app(&dir.0, First::Me, seed);
        symbols_in_one_game(&mut app, seed, &mut seen, &mut explained, &mut in_menus);
    }
    assert!(seen.is_superset(&walked_symbols()), "every symbol of the walked games came up: {seen:?}");
    assert!(
        explained.is_superset(&walked_symbols()),
        "every symbol was explained: {explained:?}"
    );
    assert_eq!(
        in_menus,
        menu_symbols(),
        "the menus of cards with moves explained the symbols they can reach"
    );
}

/// The symbols the walked games show (their decks hold no card that stops a rest; `cant_rest_board.rs`
/// shows that one on a table built for it).
fn walked_symbols() -> BTreeSet<Status> {
    BTreeSet::from([Status::Blocker, Status::CantAttack, Status::Negated])
}

/// The symbols that show on a card with moves in the walked games: Can't attack and Blocker.
/// Effects negated shows only on cards I have no moves with there, so it is explained by the
/// reader alone.
fn menu_symbols() -> BTreeSet<Status> {
    BTreeSet::from([Status::Blocker, Status::CantAttack])
}

/// Checks every position of one game until it ends or every symbol is explained.
fn symbols_in_one_game(
    app: &mut App,
    seed: u64,
    seen: &mut BTreeSet<Status>,
    explained: &mut BTreeSet<Status>,
    in_menus: &mut BTreeSet<Status>,
) {
    let mut rng = Rng::new(seed);
    for _ in 0..3_000 {
        if matches!(play(app).session.waiting(), Waiting::Over(_))
            || (explained.is_superset(&walked_symbols()) && *in_menus == menu_symbols())
        {
            return;
        }
        let board = play(app).session.board(false);
        let at = format!("seed {seed} move {}", serial(app));
        // The small cards in the banner are only read, and carry no symbols (ruling R61).
        let mut q = app
            .world_mut()
            .query_filtered::<(Entity, &CardNode), Without<BannerCard>>();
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
            let moves = uid.and_then(|u| board.find(u)).is_some_and(|b| b.actionable);
            if let Some(u) = uid
                && want
                    .iter()
                    .any(|s| !explained.contains(s) || (moves && !in_menus.contains(s)))
            {
                to_explain.push((u, want));
            }
        }
        assert_eq!(badges.len(), drawn, "{at}: no symbol off a card");
        for (uid, want) in to_explain {
            let drawn = board.find(uid).expect("drawn");
            let card = drawn.card;
            // Only a card with moves has a menu; the reader says it for every card.
            let in_menu = if drawn.actionable {
                send(app, UiCommand::Select(uid));
                app.update();
                let menu = one::<MoveSpot>(app);
                Some(texts_under(app, menu))
            } else {
                None
            };
            send(
                app,
                UiCommand::Read(Pointed {
                    card,
                    uid: Some(uid),
                }),
            );
            app.update();
            let reader = one::<CardReader>(app);
            let in_reader = texts_under(app, reader);
            for s in &want {
                let words = meaning(*s).to_owned();
                if let Some(in_menu) = &in_menu {
                    assert!(
                        in_menu.contains(&words),
                        "{at}: the menu says {words:?}: {in_menu:?}"
                    );
                    in_menus.insert(*s);
                }
                assert!(
                    in_reader.contains(&words),
                    "{at}: the reader says {words:?}: {in_reader:?}"
                );
                explained.insert(*s);
            }
            send(app, UiCommand::CloseReader);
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

/// Ruling R27: a card's spot shows a count picker in place of its "Give 1 DON!!" button. − and +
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
    let menu = one::<MoveSpot>(&mut app);
    assert!(
        under(&app, picker, menu),
        "the picker is in the Leader's spot"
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
    let mut texts = texts_under(&mut app, picker);
    texts.sort();
    assert_eq!(
        texts,
        ["+", "Give 3 DON!!", "\u{2212}"],
        "the count is only in the button's words"
    );

    let now = serial(&app);
    activate(&mut app, give);
    let after = play(&app).session.board(false);
    assert_eq!(after.me.leader.don, before.me.leader.don + 3);
    assert_eq!(after.me.don_active, active - 3);
    assert_eq!(serial(&app), now + 3, "three recorded moves");
}

/// A button of the spot, drawn for an older decision, plays nothing: a click on it after the game
/// has moved on is ignored, the picker's button included.
#[test]
fn a_stale_spot_button_plays_nothing() {
    let dir = TempDir::new("ui-stale-spot");
    let mut app = board_app(&dir.0, First::Me, 1);
    activate_position(&mut app);
    let leader = play(&app).session.board(false).me.leader.uid.expect("a uid");
    let card = card_entity(&mut app, leader);
    activate(&mut app, card);
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let old: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
    let give = one::<DonGive>(&mut app);
    assert!(!old.is_empty(), "the Leader has moves in its spot");
    // The game moves on without a redraw: the buttons are those of the decision before.
    let before = serial(&app);
    let end = play(&app)
        .session
        .options()
        .into_iter()
        .find(|o| o.action == Action::EndTurn)
        .expect("End turn");
    let now = play(&app).session.serial();
    play_mut(&mut app)
        .session
        .choose(now, end.index)
        .expect("End turn plays");
    let moved = serial(&app);
    assert!(moved > before, "the game moved");
    for button in old.into_iter().chain([give]) {
        activate(&mut app, button);
        assert_eq!(serial(&app), moved, "a stale button plays nothing");
    }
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
            spots(&mut app).is_empty(),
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
    // The banner has no hint line (ruling R55): the outline says no more can be selected.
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

/// The label of a button: its first text.
fn label_of(app: &App, button: Entity) -> Option<String> {
    let mut stack = vec![button];
    while let Some(e) = stack.pop() {
        if let Some(t) = app.world().get::<Text>(e) {
            return Some(t.0.clone());
        }
        if let Some(children) = app.world().get::<Children>(e) {
            stack.extend(children.iter().rev());
        }
    }
    None
}

/// The buttons under `root`, first to last, with their labels.
fn buttons_under(app: &App, root: Entity) -> Vec<(Entity, String)> {
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        if app.world().get::<bevy::ui_widgets::Button>(e).is_some() {
            found.push((e, label_of(app, e).unwrap_or_default()));
        }
        if let Some(children) = app.world().get::<Children>(e) {
            stack.extend(children.iter().rev());
        }
    }
    found
}

fn with_escape(app: &mut App) {
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, keys);
}

/// The reader on a Life card with a [Trigger] says "[Trigger]" once: the card's text already
/// starts with it.
#[test]
fn the_reader_says_trigger_once() {
    let dir = TempDir::new("ui-read-trigger");
    let mut app = board_app(&dir.0, First::Me, 1);
    put_at_trigger(&mut app);
    let window = one::<PopUpWindow>(&mut app);
    let mut q = app.world_mut().query_filtered::<Entity, With<CardNode>>();
    let cards: Vec<Entity> = q.iter(app.world()).collect();
    let card = cards
        .into_iter()
        .find(|&c| under(&app, c, window))
        .expect("the Life card in the window");
    activate(&mut app, card);
    app.update();
    let reader = one::<CardReader>(&mut app);
    let found: Vec<String> = texts_under(&mut app, reader)
        .into_iter()
        .filter(|t| t.contains("[Trigger]"))
        .collect();
    assert_eq!(found.len(), 1, "one line has the [Trigger] text: {found:?}");
    assert!(found[0].starts_with("[Trigger]"), "{:?}", found[0]);
    assert_eq!(found[0].matches("[Trigger]").count(), 1, "said once: {:?}", found[0]);
}

/// A click on a card with no moves opens it large and fills no spot, and a click on the backdrop
/// or Esc closes it.
#[test]
fn a_card_with_no_moves_still_opens_large() {
    let dir = TempDir::new("ui-read");
    let mut app = board_app(&dir.0, First::Me, 5);
    with_escape(&mut app);
    let leader = play(&app).session.board(false).opp.leader.clone();
    let uid = leader.uid.expect("the bot's Leader has a uid");
    assert!(!leader.actionable, "the bot's Leader has no moves");
    assert_eq!(count::<CardReader>(&mut app), 0);

    let card = card_entity(&mut app, uid);
    activate(&mut app, card);
    app.update();
    let reader = one::<CardReader>(&mut app);
    let shown = app.world().get::<CardReader>(reader).expect("a reader");
    assert_eq!((shown.card, shown.uid), (leader.card, Some(uid)));
    assert!(spots(&mut app).is_empty(), "no spot fills");
    assert_eq!(play(&app).selected, None);

    click_on(&mut app, reader);
    assert_eq!(
        count::<CardReader>(&mut app),
        0,
        "a click on the backdrop closes it"
    );

    let card = card_entity(&mut app, uid);
    activate(&mut app, card);
    app.update();
    assert_eq!(count::<CardReader>(&mut app), 1, "it opens again");
    press_escape(&mut app);
    assert_eq!(count::<CardReader>(&mut app), 0, "Esc closes it");
}

/// Ruling R72: a click elsewhere and Esc each empty the spot, a click on another card switches it
/// to that card, and a click on a button plays one move and empties it.
#[test]
fn a_click_elsewhere_or_esc_empties_the_spot() {
    let dir = TempDir::new("ui-spot-empties");
    let mut app = board_app(&dir.0, First::Me, 1);
    with_escape(&mut app);
    activate_position(&mut app);
    let board = play(&app).session.board(false);
    let (leader, stage) = (board.me.leader.uid.expect("a uid"), board.me.stage[0].uid.expect("a uid"));
    let card = card_entity(&mut app, leader);
    activate(&mut app, card);
    assert_eq!(spots(&mut app), vec![leader]);

    let other = card_entity(&mut app, stage);
    activate(&mut app, other);
    assert_eq!(spots(&mut app), vec![stage], "a click on another card switches to it");

    let hand = one::<MyHand>(&mut app);
    click_on(&mut app, hand);
    assert!(spots(&mut app).is_empty(), "a click elsewhere empties it");
    assert_eq!(play(&app).selected, None);

    let card = card_entity(&mut app, leader);
    activate(&mut app, card);
    press_escape(&mut app);
    assert!(spots(&mut app).is_empty(), "Esc empties it");
    assert_eq!(play(&app).selected, None);

    let card = card_entity(&mut app, stage);
    activate(&mut app, card);
    let spot = one::<MoveSpot>(&mut app);
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let button = q
        .iter(app.world())
        .map(|(e, _)| e)
        .find(|&e| under(&app, e, spot))
        .expect("a move in the spot");
    let now = serial(&app);
    activate(&mut app, button);
    assert!(serial(&app) > now, "the button played a move");
    assert!(spots(&mut app).is_empty(), "and the spot is empty");
}

/// A card with moves fills the spot, and **Read card** is the button under its moves.
#[test]
fn a_card_with_moves_has_read_card_in_its_spot() {
    let dir = TempDir::new("ui-read-card");
    let mut app = board_app(&dir.0, First::Me, 5);
    let uid = to_a_card_with_moves(&mut app, &mut Rng::new(3));
    let card = card_entity(&mut app, uid);
    activate(&mut app, card);
    assert_eq!(spots(&mut app), vec![uid], "a card with moves fills the spot");
    assert_eq!(count::<CardReader>(&mut app), 0);

    let menu = one::<MoveSpot>(&mut app);
    let buttons = buttons_under(&app, menu);
    let read = buttons
        .iter()
        .position(|(_, l)| l == "Read card")
        .unwrap_or_else(|| panic!("{buttons:?}"));
    assert_eq!(read, buttons.len() - 1, "it is under the card's moves: {buttons:?}");
    assert!(read >= 1, "the card's moves come first: {buttons:?}");
    activate(&mut app, buttons[read].0);
    app.update();
    let reader = one::<CardReader>(&mut app);
    let shown = app.world().get::<CardReader>(reader).expect("a reader");
    assert_eq!(shown.uid, Some(uid));
    assert!(spots(&mut app).is_empty(), "the spot empties");
}

/// Review Focus 4: a bot card opened large with Show everything on is closed when it goes off, and
/// no card back is a button.
#[test]
fn the_reader_never_shows_a_hidden_card() {
    let dir = TempDir::new("ui-read-hidden");
    let mut app = board_app(&dir.0, First::Me, 5);
    send(&mut app, UiCommand::ToggleShowAll);
    app.update();
    let secret = play(&app)
        .session
        .board(true)
        .opp
        .hand
        .into_iter()
        .find_map(|b| b.uid)
        .expect("the bot holds a card");
    let card = card_entity(&mut app, secret);
    activate(&mut app, card);
    app.update();
    assert_eq!(count::<CardReader>(&mut app), 1, "its card opens");

    send(&mut app, UiCommand::ToggleShowAll);
    app.update();
    app.update();
    assert_eq!(count::<CardReader>(&mut app), 0, "it closes with the card hidden");
    assert_eq!(play(&app).reading, None);
    let mut q = app
        .world_mut()
        .query_filtered::<(), (With<CardBack>, With<bevy::ui_widgets::Button>)>();
    assert_eq!(q.iter(app.world()).count(), 0, "no back is a button");
    assert!(count::<CardBack>(&mut app) > 0, "the bot's backs are drawn");
}

/// Review Focus 5: Esc closes only the topmost of the open things, in the order the flag dialog,
/// the reader, the spot, the trash look: a reader opened from the spot leaves the spot empty, and
/// the flag dialog over the reader closes first and holds the bot.
#[test]
fn esc_closes_only_the_topmost() {
    let dir = TempDir::new("ui-esc");
    let mut app = board_app(&dir.0, First::Me, 5);
    with_escape(&mut app);
    let uid = to_a_card_with_moves(&mut app, &mut Rng::new(3));
    let card = card_entity(&mut app, uid);
    activate(&mut app, card);
    let menu = one::<MoveSpot>(&mut app);
    let read = buttons_under(&app, menu)
        .into_iter()
        .find(|(_, l)| l == "Read card")
        .expect("Read card")
        .0;
    activate(&mut app, read);
    app.update();
    assert_eq!(count::<CardReader>(&mut app), 1);
    press_escape(&mut app);
    assert_eq!(count::<CardReader>(&mut app), 0, "Esc closes the reader");
    assert!(spots(&mut app).is_empty(), "and the spot stays empty");
    assert_eq!(play(&app).selected, None);

    // The spot is under the reader and over the trash look.
    let card = card_entity(&mut app, uid);
    activate(&mut app, card);
    send(&mut app, UiCommand::ShowTrash(Some(Whose::Mine)));
    app.update();
    assert_eq!((spots(&mut app), play(&app).trash), (vec![uid], Some(Whose::Mine)));
    press_escape(&mut app);
    assert!(spots(&mut app).is_empty(), "the first Esc empties the spot");
    assert_eq!(play(&app).trash, Some(Whose::Mine), "and leaves the trash look");
    press_escape(&mut app);
    assert_eq!(play(&app).trash, None, "the next Esc closes the trash look");

    let dir = TempDir::new("ui-esc-flag");
    let mut app = board_app(&dir.0, First::Bot, 5);
    with_escape(&mut app);
    let mine = play(&app).session.board(false).me.leader.uid.expect("a uid");
    open_tools(&mut app);
    let card = card_entity(&mut app, mine);
    activate(&mut app, card);
    app.update();
    click(&mut app, "Flag this moment");
    play_mut(&mut app).speed = BotSpeed::Fast;
    assert_eq!(count::<CardReader>(&mut app), 1);
    assert_eq!(count::<FlagDialog>(&mut app), 1, "the dialog opens over it");
    updates(&mut app, 20);
    assert_eq!(serial(&app), 0, "the bot waits");
    press_escape(&mut app);
    assert_eq!(count::<FlagDialog>(&mut app), 0, "Esc closes the dialog");
    assert_eq!(count::<CardReader>(&mut app), 1, "and only the dialog");
    press_escape(&mut app);
    assert_eq!(count::<CardReader>(&mut app), 0, "the next Esc closes the reader");
    assert_eq!(play(&app).session.playtest().flags.len(), 0, "no flag is saved");
}

/// The spot is only for a card with moves (ruling R72, as R56 amends it): selecting a card without
/// moves fills no spot.
#[test]
fn a_card_without_moves_fills_no_spot_even_when_selected() {
    let dir = TempDir::new("ui-no-spot");
    let mut app = board_app(&dir.0, First::Me, 5);
    let leader = play(&app).session.board(false).opp.leader.clone();
    assert!(!leader.actionable);
    send(&mut app, UiCommand::Select(leader.uid.expect("a uid")));
    updates(&mut app, 2);
    assert!(spots(&mut app).is_empty(), "no spot for a card with no moves");
}

/// Sends a click of `button` on `entity`, as picking does: the event an observer on the box hears.
fn click_button_on(app: &mut App, entity: Entity, button: bevy::picking::pointer::PointerButton) {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerClick};
    use bevy::picking::pointer::{Location, PointerId};
    let location = Location {
        target: NormalizedRenderTarget::None {
            width: 1280,
            height: 800,
        },
        position: Vec2::ZERO,
    };
    app.world_mut().trigger(PointerClick {
        entity,
        pointer: Pointer::new(PointerId::Mouse, location),
        button,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        duration: std::time::Duration::from_millis(80),
        count: 1,
    });
    app.update();
}

fn right_click_on(app: &mut App, entity: Entity) {
    click_button_on(app, entity, bevy::picking::pointer::PointerButton::Secondary);
}

/// The card the reader shows, if it is open.
fn reading(app: &mut App) -> Option<(optcg_cards::CardIdx, Option<Uid>)> {
    let mut q = app.world_mut().query::<&CardReader>();
    q.iter(app.world()).next().map(|r| (r.card, r.uid))
}

/// In a step that picks several, a card that can't join the selection opens the reader on a left
/// click (ruling R39 as the final review amends it), like any card with no moves.
#[test]
fn a_card_that_cant_join_the_selection_opens_the_reader() {
    let dir = TempDir::new("ui-many-closed");
    let mut app = board_app(&dir.0, First::Me, 1);
    alvida_trashes_two(&mut app);
    let board = play(&app).session.board(false);
    let many = board.many.clone().expect("a step that picks two");
    let (a, b, c) = (many.cards[0], many.cards[1], many.cards[2]);
    for card in [a, b] {
        let e = card_entity(&mut app, card);
        activate(&mut app, e);
    }
    assert_eq!(count::<CardReader>(&mut app), 0, "selecting opens no reader");
    let e = card_entity(&mut app, c);
    activate(&mut app, e);
    let want = board.find(c).expect("drawn").card;
    assert_eq!(reading(&mut app), Some((want, Some(c))), "the third card is read");
    for card in [a, b] {
        assert_eq!(
            outline(&mut app, card),
            optcg_app::style::PICKED,
            "the selection is as it was"
        );
    }
}

/// A right click on a card of a step that picks several reads it and leaves the selection alone.
#[test]
fn a_right_click_reads_a_card_of_a_picks_step_without_selecting_it() {
    let dir = TempDir::new("ui-many-right");
    let mut app = board_app(&dir.0, First::Me, 1);
    alvida_trashes_two(&mut app);
    let board = play(&app).session.board(false);
    let many = board.many.clone().expect("a step that picks two");
    let (a, b) = (many.cards[0], many.cards[1]);
    assert_eq!(
        outline(&mut app, b),
        optcg_app::style::ACTIONABLE,
        "the second card can be selected"
    );
    let e = card_entity(&mut app, b);
    right_click_on(&mut app, e);
    let want = board.find(b).expect("drawn").card;
    assert_eq!(reading(&mut app), Some((want, Some(b))), "it is read");
    assert_eq!(
        outline(&mut app, b),
        optcg_app::style::ACTIONABLE,
        "and not selected"
    );
    send(&mut app, UiCommand::CloseReader);
    app.update();

    let e = card_entity(&mut app, a);
    activate(&mut app, e);
    let e = card_entity(&mut app, a);
    right_click_on(&mut app, e);
    assert_eq!(count::<CardReader>(&mut app), 1, "a selected card is read too");
    assert_eq!(
        outline(&mut app, a),
        optcg_app::style::PICKED,
        "and stays selected"
    );
}

/// A card of a search I can't take is faded, and a left click on it reads it (ruling R54).
#[test]
fn a_faded_card_of_a_search_opens_the_reader() {
    let dir = TempDir::new("ui-faded-read");
    let mut app = board_app(&dir.0, First::Me, 1);
    let session = search_session(&app);
    let popup = session.board(false).popup.expect("the search's window");
    play_mut(&mut app).session = session;
    play_mut(&mut app).dirty = true;
    app.update();
    let shut = popup
        .cards
        .iter()
        .find(|b| b.uid.is_some() && !b.actionable)
        .expect("a card I can't take");
    let uid = shut.uid.expect("a uid");
    let card = card_entity_in_window(&mut app, uid);
    assert!(app.world().get::<Faded>(card).is_some(), "it is faded");
    activate(&mut app, card);
    assert_eq!(reading(&mut app), Some((shut.card, Some(uid))));
}

/// A right click on a card with moves reads it, and its menu doesn't open.
#[test]
fn a_right_click_on_a_card_with_moves_reads_it() {
    let dir = TempDir::new("ui-right-moves");
    let mut app = board_app(&dir.0, First::Me, 5);
    let uid = to_a_card_with_moves(&mut app, &mut Rng::new(3));
    let card = card_entity(&mut app, uid);
    right_click_on(&mut app, card);
    let want = play(&app).session.board(false).find(uid).expect("drawn").card;
    assert_eq!(reading(&mut app), Some((want, Some(uid))));
    assert!(spots(&mut app).is_empty(), "no spot fills");
    assert_eq!(play(&app).selected, None);
}

/// A right click on a card back, a face-down Life card or a deck pile does nothing, with Show
/// everything off or on.
#[test]
fn a_right_click_on_a_hidden_card_does_nothing() {
    let dir = TempDir::new("ui-right-hidden");
    let mut app = board_app(&dir.0, First::Me, 5);
    for show in [false, true] {
        if show {
            send(&mut app, UiCommand::ToggleShowAll);
            app.update();
        }
        let mut hidden: Vec<Entity> = entities_with::<CardBack>(&mut app);
        hidden.extend(entities_with::<DeckPile>(&mut app));
        let mut q = app.world_mut().query::<(Entity, &LifeCard)>();
        hidden.extend(q.iter(app.world()).filter(|(_, l)| !l.face_up).map(|(e, _)| e));
        let backs = entities_with::<CardBack>(&mut app).len();
        assert_eq!(backs > 0, !show, "the bot's backs are drawn unless shown");
        assert!(hidden.len() > backs, "decks are drawn too: {}", hidden.len());
        for e in hidden {
            right_click_on(&mut app, e);
            assert_eq!(count::<CardReader>(&mut app), 0, "show {show}");
            assert_eq!(play(&app).reading, None);
        }
    }
}

fn entities_with<C: Component>(app: &mut App) -> Vec<Entity> {
    let mut q = app.world_mut().query_filtered::<Entity, With<C>>();
    q.iter(app.world()).collect()
}

/// Leaving the game for the start screen takes the open reader with the board.
#[test]
fn going_back_to_the_start_screen_closes_the_reader() {
    let dir = TempDir::new("ui-reader-back");
    let mut app = board_app(&dir.0, First::Me, 5);
    let leader = play(&app).session.board(false).opp.leader.clone();
    let card = card_entity(&mut app, leader.uid.expect("a uid"));
    activate(&mut app, card);
    app.update();
    assert_eq!(count::<CardReader>(&mut app), 1, "the reader is open");
    send(&mut app, UiCommand::BackToStart);
    updates(&mut app, 3);
    assert_eq!(screen(&app), optcg_app::Screen::Start);
    assert_eq!(count::<CardReader>(&mut app), 0, "no reader is left over the start screen");
}

// The pop-up window (ruling R59): a search or a trash pick over the table, its cards taken by
// selecting them and pressing confirm.

/// A board at Mr. 3's search of four cards, `top`, with five other cards in my hand.
fn search_app(dir: &std::path::Path, top: [&str; 4]) -> App {
    let mut app = board_app(dir, First::Me, 1);
    mr3_search(&mut app, 5, top);
    app
}

/// A board at Senor Pink's trash pick, with `trash` in my trash.
fn trash_pick_app(dir: &std::path::Path, trash: &[&str]) -> App {
    let mut app = board_app(dir, First::Me, 1);
    pink_trash_pick(&mut app, trash);
    app
}

/// The window's cards, first to last, each with its uid.
fn window_cards(app: &mut App) -> Vec<(Entity, Uid)> {
    let list = one::<PopUpCards>(app);
    let mut found = Vec::new();
    let mut stack = vec![list];
    while let Some(e) = stack.pop() {
        if let Some(c) = app.world().get::<CardNode>(e) {
            found.push((e, c.uid.expect("a window card has a uid")));
        }
        if let Some(children) = app.world().get::<Children>(e) {
            stack.extend(children.iter().rev());
        }
    }
    found
}

fn is_filled(app: &App, card: Entity) -> bool {
    app.world()
        .get::<Children>(card)
        .is_some_and(|c| c.iter().any(|k| app.world().get::<Filled>(k).is_some()))
}

/// The window's confirm button: its label, and whether it can be pressed.
fn confirm(app: &mut App) -> (Entity, String, bool) {
    let button = one::<ConfirmButton>(app);
    let label = label_of(app, button).expect("a label");
    let enabled = app
        .world()
        .get::<bevy::ui::InteractionDisabled>(button)
        .is_none();
    (button, label, enabled)
}

/// The cards the window's step lets me take.
fn takeable(app: &App) -> Vec<Uid> {
    play(app)
        .session
        .board(false)
        .popup
        .and_then(|p| p.take)
        .expect("the window takes cards")
        .offered
}

#[test]
fn a_search_opens_the_window() {
    let dir = TempDir::new("ui-search-window");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let window = one::<PopUpWindow>(&mut app);
    assert_eq!(
        app.world().get::<PopUpWindow>(window).map(|w| w.0),
        Some(Window::Moment(optcg_play::popup::PopUpKind::Search))
    );
    let title = one::<PopUpTitle>(&mut app);
    let title = label_of(&app, title).expect("a title");
    assert!(title.ends_with("the top 4 cards of your deck"), "{title:?}");
    let flow = one::<FlowLine>(&mut app);
    assert_eq!(
        label_of(&app, flow).as_deref(),
        Some("Deck → Hand up to 1 · The rest → Bottom of deck")
    );
    let steps = one::<StepsLine>(&mut app);
    let steps = texts_under(&mut app, steps);
    assert!(steps.contains(&"1 Choose".to_owned()), "{steps:?}");
    assert!(steps.contains(&"2 Order the rest".to_owned()), "{steps:?}");
    let cards = window_cards(&mut app);
    assert_eq!(cards.len(), 4);
    let (_, label, enabled) = confirm(&mut app);
    assert_eq!((label.as_str(), enabled), ("Take to hand · 0/1", false));
    one::<NoneButton>(&mut app);

    // Its pick options have no button of their own.
    let options = play(&app).session.options();
    let mut q = app.world_mut().query::<&OptionButton>();
    let buttons: Vec<usize> = q.iter(app.world()).map(|b| b.index).collect();
    for o in options.iter().filter(|o| matches!(o.action, Action::Pick(_))) {
        assert!(!buttons.contains(&o.index), "{} has a button", o.label);
    }
    no_window_card_opens_a_menu(&mut app);
    let dir = TempDir::new("ui-window-no-menu-faded");
    no_window_card_opens_a_menu(&mut search_app(&dir.0, NOTHING_TO_TAKE));
    let dir = TempDir::new("ui-window-no-menu-trash");
    no_window_card_opens_a_menu(&mut trash_pick_app(&dir.0, &[PURPLE_EVENT, FILLER, GREEN_EVENT]));
}

/// A click on each card of the window in turn opens no menu. A click redraws the window, so each
/// pass takes its cards again.
fn no_window_card_opens_a_menu(app: &mut App) {
    let n = window_cards(app).len();
    assert!(n >= 3);
    for i in 0..n {
        let (card, _) = window_cards(app)[i];
        activate(app, card);
        assert!(spots(app).is_empty(), "card {i} of the window opened a menu");
    }
}

#[test]
fn select_then_confirm_takes_the_card() {
    let dir = TempDir::new("ui-select-confirm");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let uid = takeable(&app)[0];
    let card = card_entity_in_window(&mut app, uid);
    activate(&mut app, card);
    let card = card_entity_in_window(&mut app, uid);
    assert!(is_filled(&app, card), "the selected card is filled");
    assert_eq!(outline(&mut app, uid), optcg_app::style::PICKED);
    let (_, label, enabled) = confirm(&mut app);
    assert_eq!((label.as_str(), enabled), ("Take to hand · 1/1", true));

    activate(&mut app, card);
    let card = card_entity_in_window(&mut app, uid);
    assert!(!is_filled(&app, card), "a second click unselects it");
    let (_, label, enabled) = confirm(&mut app);
    assert_eq!((label.as_str(), enabled), ("Take to hand · 0/1", false));

    activate(&mut app, card);
    let (button, _, _) = confirm(&mut app);
    let hand = play(&app).session.board(false).me.hand.len();
    activate(&mut app, button);
    let board = play(&app).session.board(false);
    assert!(board.me.hand.iter().any(|b| b.uid == Some(uid)), "it is in my hand");
    assert_eq!(board.me.hand.len(), hand + 1);
}

/// The window's box of the card `uid`.
fn card_entity_in_window(app: &mut App, uid: Uid) -> Entity {
    window_cards(app)
        .into_iter()
        .find(|&(_, u)| u == uid)
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("card {uid} is in the window"))
}

#[test]
fn none_takes_nothing() {
    let dir = TempDir::new("ui-none");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let hand = play(&app).session.board(false).me.hand.clone();
    let none = one::<NoneButton>(&mut app);
    activate(&mut app, none);
    let board = play(&app).session.board(false);
    assert_eq!(board.me.hand, hand, "my hand is as it was");
    assert!(board.arrange.is_some(), "the put-back is next");
    assert_eq!(
        window_kind(&mut app),
        Window::Moment(optcg_play::popup::PopUpKind::PutBack),
        "the window is the put-back now"
    );
}

#[test]
fn a_second_card_replaces_the_one_selected() {
    let dir = TempDir::new("ui-replace");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let offered = takeable(&app);
    let (a, b) = (offered[0], offered[1]);
    let first = card_entity_in_window(&mut app, a);
    activate(&mut app, first);
    let second = card_entity_in_window(&mut app, b);
    activate(&mut app, second);
    assert_eq!(play(&app).picked(), [b]);
    let (_, label, _) = confirm(&mut app);
    assert_eq!(label, "Take to hand · 1/1");
    let (first, second) = (card_entity_in_window(&mut app, a), card_entity_in_window(&mut app, b));
    assert!(!is_filled(&app, first) && is_filled(&app, second));
}

#[test]
fn a_selection_ends_with_its_decision() {
    let dir = TempDir::new("ui-selection-ends");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let uid = takeable(&app)[0];
    let card = card_entity_in_window(&mut app, uid);
    activate(&mut app, card);
    assert_eq!(play(&app).picked(), [uid]);
    let (button, _, _) = confirm(&mut app);
    activate(&mut app, button);
    assert_eq!(play(&app).picked(), Vec::<Uid>::new());
}

#[test]
fn two_copies_are_told_apart() {
    let dir = TempDir::new("ui-two-copies");
    let mut app = trash_pick_app(&dir.0, &[PURPLE_EVENT, PURPLE_EVENT, GREEN_EVENT]);
    let offered = takeable(&app);
    assert_eq!(offered.len(), 2, "both copies can be taken");
    let hand = play(&app).session.board(false).me.hand.len();
    let card = card_entity_in_window(&mut app, offered[1]);
    activate(&mut app, card);
    let cards = window_cards(&mut app);
    let filled: Vec<Uid> = cards
        .iter()
        .filter(|&&(e, _)| is_filled(&app, e))
        .map(|&(_, u)| u)
        .collect();
    assert_eq!(filled, [offered[1]], "exactly the copy clicked is filled");
    let (button, _, _) = confirm(&mut app);
    activate(&mut app, button);
    let board = play(&app).session.board(false);
    assert_eq!(board.me.hand.len(), hand + 1);
    assert!(board.me.hand.iter().any(|b| b.uid == Some(offered[1])), "that copy is in my hand");
    assert!(!board.me.hand.iter().any(|b| b.uid == Some(offered[0])));
}

#[test]
fn a_trash_pick_opens_the_window_with_the_whole_trash() {
    let dir = TempDir::new("ui-trash-window");
    let mut app = trash_pick_app(&dir.0, &[PURPLE_EVENT, FILLER, GREEN_EVENT]);
    let window = one::<PopUpWindow>(&mut app);
    assert_eq!(
        app.world().get::<PopUpWindow>(window).map(|w| w.0),
        Some(Window::Moment(optcg_play::popup::PopUpKind::TrashPick))
    );
    let trash: Vec<Uid> = play(&app)
        .session
        .board(false)
        .popup
        .expect("a window")
        .cards
        .iter()
        .filter_map(|b| b.uid)
        .collect();
    assert_eq!(trash.len(), 3);
    let cards = window_cards(&mut app);
    assert_eq!(cards.iter().map(|c| c.1).collect::<Vec<_>>(), trash, "the whole trash");
    let offered = takeable(&app);
    assert_eq!(offered.len(), 1);
    for (card, uid) in cards {
        assert_eq!(
            app.world().get::<Faded>(card).is_some(),
            !offered.contains(&uid),
            "only the cards I can't take are faded"
        );
    }
    let (_, label, enabled) = confirm(&mut app);
    assert_eq!((label.as_str(), enabled), ("Take to hand · 0/1", false));
}

/// The pile of `whose` trash.
fn trash_pile(app: &mut App, whose: Whose) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &TrashPile)>();
    q.iter(app.world())
        .find(|(_, t)| t.0 == whose)
        .map(|(e, _)| e)
        .expect("a Trash pile")
}

/// The windows the board holds, by what they are for.
fn windows(app: &mut App) -> Vec<Window> {
    let mut q = app.world_mut().query::<&PopUpWindow>();
    q.iter(app.world()).map(|w| w.0).collect()
}

/// The small cards in the banner, first to last: each one's card.
fn banner_cards(app: &mut App) -> Vec<optcg_cards::CardIdx> {
    let banner = one::<Banner>(app);
    let mut q = app.world_mut().query_filtered::<(Entity, &CardNode), With<BannerCard>>();
    let found: Vec<(Entity, optcg_cards::CardIdx)> =
        q.iter(app.world()).map(|(e, c)| (e, c.card)).collect();
    let mut inside: Vec<(Entity, optcg_cards::CardIdx)> =
        found.into_iter().filter(|&(e, _)| under(app, e, banner)).collect();
    // Spawn order is reading order here: sort by entity index is not, so walk the tree.
    let mut order = Vec::new();
    let mut stack = vec![banner];
    while let Some(e) = stack.pop() {
        order.push(e);
        if let Some(children) = app.world().get::<Children>(e) {
            stack.extend(children.iter().rev());
        }
    }
    inside.sort_by_key(|(e, _)| order.iter().position(|o| o == e));
    inside.into_iter().map(|(_, c)| c).collect()
}

/// Ruling R61: a click on a Trash pile opens the window, look only, on that trash: its title, every
/// card oldest first at the window's size, a Close button and nothing that takes cards. A click
/// on the other pile, or the header's button for it, switches it; a click on the pile of the trash
/// shown leaves the look open; Esc closes it. The viewer over the mat is gone.
#[test]
fn the_trash_look_opens_in_the_window() {
    let dir = TempDir::new("ui-trash-look");
    let mut app = board_app(&dir.0, First::Me, 1);
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, keys);
    put_in_position(&mut app, |s| {
        s.trash(Seat::P0, &[FILLER, PURPLE_EVENT, GREEN_EVENT])
            .trash(Seat::P1, &[FILLER, FILLER])
    });
    assert!(windows(&mut app).is_empty(), "no window until a click");
    let board = play(&app).session.board(false);
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    assert_eq!(windows(&mut app), vec![Window::Trash(Whose::Mine)]);
    let window = one::<PopUpWindow>(&mut app);
    let title = one::<PopUpTitle>(&mut app);
    assert_eq!(
        label_of(&app, title).as_deref(),
        Some("Your trash (3), oldest first")
    );
    let list = one::<PopUpCards>(&mut app);
    let mut q = app.world_mut().query::<(Entity, &CardNode)>();
    let shown: Vec<optcg_cards::CardIdx> = q
        .iter(app.world())
        .filter(|&(e, _)| under(&app, e, list))
        .map(|(_, c)| c.card)
        .collect();
    assert_eq!(
        shown,
        board.me.trash.iter().map(|b| b.card).collect::<Vec<_>>(),
        "every card of my trash, oldest first"
    );
    assert!(
        texts_under(&mut app, window).contains(&"Close".to_owned()),
        "a Close button"
    );
    assert_eq!(count::<ConfirmButton>(&mut app), 0, "it takes nothing");
    assert_eq!(count::<NoneButton>(&mut app), 0);

    // A click on the pile of the trash shown never closes the look.
    let same = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, same);
    assert_eq!(windows(&mut app), vec![Window::Trash(Whose::Mine)], "the same pile leaves it open");
    // The header's button for the other trash switches it.
    click(&mut app, "The bot's trash (2)");
    assert_eq!(windows(&mut app), vec![Window::Trash(Whose::Bots)], "the button switches it");
    let title = one::<PopUpTitle>(&mut app);
    assert_eq!(
        label_of(&app, title).as_deref(),
        Some("The bot's trash (2), oldest first")
    );
    // A click on a pile opens that trash: the other pile, too, if it can be reached.
    let mine = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, mine);
    assert_eq!(windows(&mut app), vec![Window::Trash(Whose::Mine)], "a pile click opens its trash");
    click(&mut app, "The bot's trash (2)");
    press_escape(&mut app);
    assert!(windows(&mut app).is_empty(), "Esc closes it");
    assert_eq!(play(&app).trash, None);
}

/// Ruling R61: one window at a time. A move that opens a moment closes the trash look, so Mr. 3's
/// search is the window and I am not still looking at a trash.
#[test]
fn a_moment_closes_the_trash_look() {
    let dir = TempDir::new("ui-moment-closes-look");
    let mut app = board_app(&dir.0, First::Me, 1);
    // Mr. 3's search, with my trash open in Main before I play him.
    put_in_position(&mut app, |s| {
        s.hand(Seat::P0, &[SEARCHER])
            .deck(Seat::P0, &[CROSS_GUILD_TOP[0], CROSS_GUILD_TOP[1], CROSS_GUILD_TOP[2], CROSS_GUILD_TOP[3], FILLER, FILLER, FILLER, FILLER])
            .trash(Seat::P0, &[FILLER, FILLER])
            .don(Seat::P0, 10, 0, 0)
    });
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    assert_eq!(windows(&mut app), vec![Window::Trash(Whose::Mine)]);
    let options = play(&app).session.options();
    let mr3 = options
        .iter()
        .find(|o| o.label.starts_with("Play"))
        .unwrap_or_else(|| panic!("Mr. 3 can be played: {options:?}"));
    let (now, index) = (serial(&app), mr3.index);
    send(&mut app, UiCommand::Choose { serial: now, index });
    updates(&mut app, 3);
    assert!(play(&app).session.board(false).popup.is_some(), "Mr. 3 shows me four cards");
    assert_eq!(
        windows(&mut app),
        vec![Window::Moment(optcg_play::popup::PopUpKind::Search)],
        "the window is the search"
    );
    assert_eq!(play(&app).trash, None, "and the trash look is closed");
}

/// Ruling R61: an effect that only shows me a card, Rocks.D.Xebec's reveal, opens no window: its
/// card resolving and the revealed card sit small in the banner, with its **Confirm the reveal**
/// button.
#[test]
fn a_reveal_sits_small_in_the_banner() {
    let dir = TempDir::new("ui-reveal-banner");
    let mut app = board_app(&dir.0, First::Me, 1);
    put_at_rocks_reveal(&mut app);
    let board = play(&app).session.board(false);
    assert!(board.popup.is_none(), "a reveal is no window moment");
    assert_eq!(count::<PopUpWindow>(&mut app), 0);
    let rocks = app
        .world()
        .resource::<optcg_app::Library>()
        .db
        .idx("OP17-039")
        .expect("Rocks.D.Xebec");
    let revealed = board.tray.as_ref().expect("the revealed card").cards[0].card;
    assert_eq!(
        banner_cards(&mut app),
        vec![rocks, revealed],
        "Rocks resolving, then the revealed card, in the banner"
    );
    let banner = one::<Banner>(&mut app);
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let buttons: Vec<Entity> = q.iter(app.world()).map(|(e, _)| e).collect();
    assert!(
        buttons
            .into_iter()
            .any(|b| under(&app, b, banner) && label_of(&app, b).as_deref() == Some("Confirm the reveal")),
        "Confirm the reveal is a banner button"
    );
}

/// Review Focus 5: the bot's searches and effects never open the window, with Show everything off
/// or on. The walk meets positions where the bot looks at cards (Show everything on shows its
/// tray), so the test isn't vacuous.
#[test]
fn the_bots_searches_never_open_the_window() {
    let dir = TempDir::new("ui-bot-window");
    let mut bot_looks = 0;
    for show_all in [false, true] {
        for (mine, bots, seed) in GAMES {
            let mut app = board_app_for(
                &dir.0,
                |app| GameSetup {
                    mine: deck(app, mine),
                    bots: deck(app, bots),
                    me: Seat::P0,
                    first: First::Me,
                    seed,
                },
                |_| {},
            );
            play_mut(&mut app).show_all = show_all;
            let mut rng = Rng::new(seed);
            for _ in 0..1_500 {
                if matches!(play(&app).session.waiting(), Waiting::Over(_)) {
                    break;
                }
                if play(&app).session.waiting() == Waiting::Bot {
                    let board = play(&app).session.board(true);
                    bot_looks += usize::from(show_all && board.tray.is_some());
                    let mut q = app.world_mut().query::<&PopUpWindow>();
                    assert!(
                        q.iter(app.world()).all(|w| !matches!(w.0, Window::Moment(_))),
                        "a window for the bot's move {} (show everything {show_all})",
                        serial(&app)
                    );
                    send(&mut app, UiCommand::NextBotMove);
                    app.update();
                } else {
                    update_choosing(&mut app, &mut rng);
                }
                app.update();
            }
        }
    }
    assert!(bot_looks > 0, "the bot looked at cards meanwhile");
}

#[test]
fn window_cards_read_without_choosing() {
    use bevy::picking::pointer::PointerButton;
    let dir = TempDir::new("ui-window-read");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let uid = takeable(&app)[0];
    let card = card_entity_in_window(&mut app, uid);
    right_click_on(&mut app, card);
    assert!(reading(&mut app).is_some_and(|(_, u)| u == Some(uid)), "a right click reads");
    assert_eq!(play(&app).picked(), Vec::<Uid>::new(), "and selects nothing");
    let reader = one::<CardReader>(&mut app);
    let window = one::<PopUpWindow>(&mut app);
    let z = |app: &App, e| app.world().get::<GlobalZIndex>(e).expect("a z index").0;
    assert!(z(&app, reader) > z(&app, window), "the reader is over the window");
    click_button_on(&mut app, reader, PointerButton::Primary);
    send(&mut app, UiCommand::CloseReader);
    app.update();

    // A card I can't take is faded, and a left click reads it. Here nothing can be taken.
    let dir = TempDir::new("ui-window-read-faded");
    let mut app = search_app(&dir.0, NOTHING_TO_TAKE);
    let (card, uid) = window_cards(&mut app)[0];
    assert!(app.world().get::<Faded>(card).is_some());
    activate(&mut app, card);
    assert!(reading(&mut app).is_some_and(|(_, u)| u == Some(uid)), "a left click reads");
    assert_eq!(play(&app).picked(), Vec::<Uid>::new());
}

// The put-back and the Life [Trigger] in the pop-up window (ruling R60).

/// The window's kind, when the board holds exactly one window.
fn window_kind(app: &mut App) -> Window {
    let window = one::<PopUpWindow>(app);
    app.world().get::<PopUpWindow>(window).expect("a window").0
}

/// The color of the text `words` under the steps line.
fn step_color(app: &mut App, words: &str) -> Color {
    let steps = one::<StepsLine>(app);
    let mut q = app.world_mut().query::<(Entity, &Text, &TextColor)>();
    let found: Vec<(Entity, String, Color)> = q
        .iter(app.world())
        .map(|(e, t, c)| (e, t.0.clone(), c.0))
        .collect();
    found
        .into_iter()
        .find(|(e, t, _)| t == words && under(app, *e, steps))
        .map(|(_, _, c)| c)
        .unwrap_or_else(|| panic!("the steps line says {words:?}"))
}

/// The window is the put-back of a search, at its second step, with `n` cards that go back.
fn assert_put_back_after_search(app: &mut App, n: usize) {
    assert_eq!(
        window_kind(app),
        Window::Moment(optcg_play::popup::PopUpKind::PutBack)
    );
    assert_eq!(
        step_color(app, "2 Order the rest"),
        optcg_app::style::TEXT,
        "the order step is lit"
    );
    assert_eq!(step_color(app, "1 Choose"), optcg_app::style::MUTED);
    assert_eq!(put_back_row(app).len(), n, "the cards to put back, in the window");
    one::<PutBackButton>(app);
}

#[test]
fn the_put_back_follows_the_search_in_the_window() {
    let dir = TempDir::new("ui-put-back-window");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let uid = takeable(&app)[0];
    let card = card_entity_in_window(&mut app, uid);
    activate(&mut app, card);
    let (button, _, _) = confirm(&mut app);
    activate(&mut app, button);
    assert!(play(&app).session.board(false).arrange.is_some(), "the put-back is next");
    assert_put_back_after_search(&mut app, 3);
    assert_eq!(count::<NoneButton>(&mut app), 0);
    assert_eq!(count::<ConfirmButton>(&mut app), 0);
}

#[test]
fn a_search_with_nothing_to_take_opens_on_the_order() {
    let dir = TempDir::new("ui-nothing-to-take");
    let mut app = search_app(&dir.0, NOTHING_TO_TAKE);
    let none = one::<NoneButton>(&mut app);
    activate(&mut app, none);
    assert_put_back_after_search(&mut app, 4);
}

#[test]
fn a_put_back_with_no_search_has_no_steps() {
    let dir = TempDir::new("ui-put-back-plain");
    let mut app = board_app(&dir.0, First::Me, 1);
    let game = put_at_bottom_game(&app);
    play_mut(&mut app).session = optcg_play::session::Session::around(game, Seat::P0);
    play_mut(&mut app).dirty = true;
    updates(&mut app, 3);
    assert_eq!(
        window_kind(&mut app),
        Window::Moment(optcg_play::popup::PopUpKind::PutBack)
    );
    assert_eq!(count::<StepsLine>(&mut app), 0);
    assert_eq!(count::<FlowLine>(&mut app), 0);
    assert_eq!(put_back_row(&mut app).len(), 2, "the two cards, in the window");
    let button = one::<PutBackButton>(&mut app);
    assert_eq!(texts_under(&mut app, button), vec!["Put on bottom".to_owned()]);
}

/// The [Trigger] position, built twice: the app's, and a session beside it to say what the same
/// option gives.
fn trigger_app(dir: &std::path::Path) -> App {
    let mut app = board_app(dir, First::Me, 1);
    put_at_trigger(&mut app);
    app
}

/// What `Choose` of option `index` writes last in the log at the [Trigger] position, played on a
/// session of its own.
fn log_after_choosing(app: &App, index: usize) -> String {
    let mut session = optcg_play::session::Session::around(trigger_game(app), Seat::P0);
    let now = session.serial();
    session.choose(now, index).expect("the option plays");
    session.log().last().expect("a log line").text.clone()
}

#[test]
fn a_trigger_opens_the_window() {
    let dir = TempDir::new("ui-trigger");
    let mut app = trigger_app(&dir.0);
    let popup = play(&app).session.board(false).popup.expect("the trigger's window");
    let choice = popup.trigger.expect("the two buttons");
    assert_eq!(
        window_kind(&mut app),
        Window::Moment(optcg_play::popup::PopUpKind::Trigger)
    );
    let window = one::<PopUpWindow>(&mut app);
    // One card, at the [Trigger] card's size (the table's scale is 1 without a window).
    let mut q = app.world_mut().query::<(Entity, &CardNode, &Node)>();
    let inside: Vec<(Entity, Val, Val)> = q
        .iter(app.world())
        .filter(|(e, ..)| under(&app, *e, window))
        .map(|(e, _, n)| (e, n.width, n.height))
        .collect();
    assert_eq!(inside.len(), 1, "the Life card alone");
    assert_eq!(
        (inside[0].1, inside[0].2),
        (px(optcg_app::TRIGGER_CARD.0), px(optcg_app::TRIGGER_CARD.1))
    );
    // Beside it, its [Trigger] text.
    let card = popup.cards[0].card;
    let want = play(&app).session.detail(card).trigger;
    assert!(!want.is_empty(), "the card has a [Trigger] text");
    assert!(
        texts_under(&mut app, window).iter().any(|t| t.contains(&want)),
        "the window says {want:?}"
    );
    // The banner has no button for the moment, and the two options have one each, in the window.
    assert_eq!(count::<PromptButtons>(&mut app), 0, "the banner has no buttons");
    let mut q = app.world_mut().query::<(Entity, &OptionButton)>();
    let options: Vec<(Entity, usize)> = q.iter(app.world()).map(|(e, b)| (e, b.index)).collect();
    assert_eq!(options.len(), 2, "two option buttons");
    for &(e, _) in &options {
        assert!(under(&app, e, window));
    }
    let use_it = one::<UseTrigger>(&mut app);
    let dont = one::<DontUseTrigger>(&mut app);
    assert_eq!(label_of(&app, use_it).as_deref(), Some("Use [Trigger]"));
    assert_eq!(label_of(&app, dont).as_deref(), Some("Don't use"));

    // A left click on the card reads it, and plays nothing.
    let now = serial(&app);
    activate(&mut app, inside[0].0);
    assert_eq!(reading(&mut app).map(|(c, _)| c), Some(card));
    assert_eq!(serial(&app), now);
    send(&mut app, UiCommand::CloseReader);
    app.update();

    // Use [Trigger] plays the Trigger option, as Choose of its index does.
    let want_log = log_after_choosing(&app, choice.use_it);
    let use_it = one::<UseTrigger>(&mut app);
    activate(&mut app, use_it);
    assert_eq!(serial(&app), now + 1);
    assert_eq!(play(&app).session.log().last().expect("a line").text, want_log);

    // In a fresh copy, Don't use plays NoTrigger.
    let dir = TempDir::new("ui-trigger-dont");
    let mut app = trigger_app(&dir.0);
    let want_log = log_after_choosing(&app, choice.dont);
    let dont = one::<DontUseTrigger>(&mut app);
    activate(&mut app, dont);
    assert_eq!(serial(&app), now + 1);
    assert_eq!(play(&app).session.log().last().expect("a line").text, want_log);
    assert_ne!(want_log, log_after_choosing(&app, choice.use_it), "the two options differ");
}

// Hide (ruling R62): the window tucked into a bar at the foot of the table.

/// Presses the window's Hide button.
fn hide(app: &mut App) {
    let button = one::<HideButton>(app);
    activate(app, button);
}

/// The moment's windows the board draws.
fn moment_windows(app: &mut App) -> usize {
    windows(app)
        .into_iter()
        .filter(|w| matches!(w, Window::Moment(_)))
        .count()
}

#[test]
fn hide_tucks_the_window_into_a_bar() {
    let dir = TempDir::new("ui-hide");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    let title = one::<PopUpTitle>(&mut app);
    let title = label_of(&app, title).expect("a title");
    let uid = takeable(&app)[0];
    let card = card_entity_in_window(&mut app, uid);
    activate(&mut app, card);
    assert_eq!(play(&app).picked(), [uid]);
    assert!(!play(&app).popup_is_hidden());
    assert_eq!(count::<PopUpBar>(&mut app), 0, "no bar while the window is up");
    let waiting = serial(&app);

    hide(&mut app);
    assert!(play(&app).popup_is_hidden());
    assert_eq!(moment_windows(&mut app), 0, "the window is gone");
    assert_eq!(count::<PopUpBar>(&mut app), 1, "its bar is there");
    let bar = one::<PopUpBar>(&mut app);
    assert_eq!(label_of(&app, bar), Some("Show the window".to_string()));
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let words: Vec<String> = q
        .iter(app.world())
        .filter(|(e, _)| app.world().get::<ChildOf>(*e).is_some_and(|p| p.parent() == bar))
        .map(|(_, t)| t.0.clone())
        .collect();
    assert_eq!(words, ["Show the window".to_string(), title.clone()], "the bar's two lines");

    // The table is as with no window: a card of my hand reads.
    let mine = play(&app).session.board(false).me.hand[0].uid.expect("a uid");
    let hand_card = card_entity(&mut app, mine);
    activate(&mut app, hand_card);
    assert_eq!(count::<CardReader>(&mut app), 1, "the reader opens");
    send(&mut app, UiCommand::CloseReader);
    app.update();

    // The game waits on my decision, however fast the bot is.
    play_mut(&mut app).speed = BotSpeed::Fast;
    updates(&mut app, 30);
    assert_eq!(serial(&app), waiting, "nothing plays for a hidden window");
    assert!(play(&app).popup_is_hidden());

    let bar = one::<PopUpBar>(&mut app);
    activate(&mut app, bar);
    assert!(!play(&app).popup_is_hidden());
    assert_eq!(count::<PopUpBar>(&mut app), 0);
    assert_eq!(moment_windows(&mut app), 1, "the window is back");
    assert_eq!(play(&app).picked(), [uid], "with my selection as it was");
    let card = card_entity_in_window(&mut app, uid);
    assert!(is_filled(&app, card), "the card is still selected");
}

/// Whether the player labels, "Bot" and "You", are hidden, in the order Bot, You.
fn labels_hidden(app: &mut App) -> Vec<bool> {
    let mut q = app.world_mut().query::<(&PlayerLabel, &Visibility)>();
    let mut all: Vec<(Whose, bool)> =
        q.iter(app.world()).map(|(l, v)| (l.0, *v == Visibility::Hidden)).collect();
    all.sort_by_key(|(w, _)| *w == Whose::Mine);
    all.into_iter().map(|(_, h)| h).collect()
}

/// The labels in the left margin would show a stub at the window's edge, so they are hidden
/// while a window or a trash look is drawn, and show with none or with the window hidden.
#[test]
fn the_player_labels_hide_under_a_window() {
    let dir = TempDir::new("ui-labels");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    assert_eq!(labels_hidden(&mut app), [true, true], "a window is up");
    hide(&mut app);
    assert_eq!(labels_hidden(&mut app), [false, false], "the window is hidden");
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    assert_eq!(windows(&mut app), vec![Window::Trash(Whose::Mine)]);
    assert_eq!(labels_hidden(&mut app), [true, true], "a trash look is up");
    send(&mut app, UiCommand::ShowTrash(None));
    app.update();
    assert_eq!(labels_hidden(&mut app), [false, false], "the look is closed");
    send(&mut app, UiCommand::ShowPopUp);
    app.update();
    assert_eq!(labels_hidden(&mut app), [true, true], "the window is shown again");
    let dir = TempDir::new("ui-labels-none");
    let mut app = board_app(&dir.0, First::Me, 1);
    assert_eq!(labels_hidden(&mut app), [false, false], "no window");
}

#[test]
fn the_trash_look_shows_over_the_hidden_window() {
    let dir = TempDir::new("ui-hide-trash");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    hide(&mut app);
    let pile = trash_pile(&mut app, Whose::Mine);
    activate(&mut app, pile);
    assert_eq!(windows(&mut app), vec![Window::Trash(Whose::Mine)]);
    assert_eq!(count::<PopUpBar>(&mut app), 0, "the look is over the bar's place");
    assert_eq!(count::<HideButton>(&mut app), 0, "a look has no Hide");
    send(&mut app, UiCommand::ShowTrash(None));
    app.update();
    assert_eq!(count::<PopUpBar>(&mut app), 1, "the bar is back");
    assert!(windows(&mut app).is_empty());
    assert!(play(&app).popup_is_hidden());
}

#[test]
fn esc_leaves_the_window_alone() {
    let dir = TempDir::new("ui-hide-esc");
    let mut app = search_app(&dir.0, CROSS_GUILD_TOP);
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, keys);
    let uid = takeable(&app)[0];
    let card = card_entity_in_window(&mut app, uid);
    activate(&mut app, card);
    press_escape(&mut app);
    assert!(!play(&app).popup_is_hidden(), "Esc doesn't hide it");
    assert_eq!(moment_windows(&mut app), 1);
    assert_eq!(play(&app).picked(), [uid]);
    hide(&mut app);
    press_escape(&mut app);
    assert!(play(&app).popup_is_hidden(), "Esc doesn't show it");
    assert_eq!(count::<PopUpBar>(&mut app), 1);
    assert_eq!(moment_windows(&mut app), 0);
}

/// Yamato (EB05-046) of mine on the field, used once this turn: the bot's turn, with its two Vergos
/// to attack with. Returns Yamato, the Vergos and my Leader.
fn yamato_used_once(app: &mut App) -> (Uid, Vec<Uid>, Uid) {
    const YAMATO: &str = "EB05-046";
    const VERGO: &str = "OP01-065";
    put_in_position(app, |s| {
        s.turn(4, Seat::P1)
            .field(Seat::P0, &[YAMATO])
            .hand(Seat::P0, &[FILLER; 4])
            .trash(Seat::P0, &[FILLER; 12])
            .life(Seat::P0, &[FILLER; 5])
            .field(Seat::P1, &[VERGO, VERGO])
            .life(Seat::P1, &[FILLER; 5])
            .don(Seat::P0, 10, 0, 0)
            .don(Seat::P1, 10, 0, 0)
    });
    let mut play = play_mut(app);
    let session = &mut play.session;
    let zone = |s: &optcg_play::session::Session, seat, z| -> Vec<Uid> {
        s.game().zone(seat, z).into_iter().map(|(u, _)| u).collect()
    };
    let yamato = zone(session, Seat::P0, optcg_core::ZoneKind::Characters)[0];
    let leader = zone(session, Seat::P0, optcg_core::ZoneKind::Leader)[0];
    let vergos = zone(session, Seat::P1, optcg_core::ZoneKind::Characters);
    assert!(session.bot_plays(Action::Attack(vergos[0])));
    assert!(session.bot_plays(Action::Pick(leader)));
    let pay = session
        .options()
        .into_iter()
        .find(|o| matches!(o.action, Action::Pick(_)))
        .expect("Yamato asks for a card to trash");
    let serial = session.serial();
    session.choose(serial, pay.index).expect("pays");
    for _ in 0..20 {
        if session.waiting() != Waiting::Me {
            break;
        }
        let next = session
            .options()
            .into_iter()
            .find(|o| {
                matches!(
                    o.action,
                    Action::Button {
                        kind: optcg_core::actions::ButtonKind::NoBlocker
                            | optcg_core::actions::ButtonKind::ResolveAttack,
                        ..
                    }
                )
            })
            .expect("a block or counter step to pass");
        let serial = session.serial();
        session.choose(serial, next.index).expect("plays");
    }
    assert_eq!(session.waiting(), Waiting::Bot, "the bot's Main Phase again");
    play.dirty = true;
    updates(app, 3);
    (yamato, vergos, leader)
}

/// Ruling R73: a card of mine that was used this turn can be selected while the bot decides, and
/// **Ask me again** in its spot makes the board ask at the next question, once.
#[test]
fn ask_me_again_asks_once() {
    let dir = TempDir::new("ui-ask-again");
    let mut app = board_app(&dir.0, First::Me, 1);
    let (yamato, vergos, leader) = yamato_used_once(&mut app);
    let card = card_entity(&mut app, yamato);
    activate(&mut app, card);
    assert_eq!(spots(&mut app), vec![yamato], "a click reaches it on the bot's turn");
    let spot = one::<MoveSpot>(&mut app);
    let ask = buttons_under(&app, spot)
        .into_iter()
        .find(|(_, l)| l == "Ask me again")
        .expect("the button is in the spot");
    activate(&mut app, ask.0);
    app.update();
    assert!(play(&app).session.asks_again(yamato));
    let spot = one::<MoveSpot>(&mut app);
    assert!(
        buttons_under(&app, spot).iter().all(|(_, l)| l != "Ask me again"),
        "it is pressed once"
    );
    assert!(texts(&mut app).iter().any(|t| t.starts_with("It will ask")), "and the spot says so");

    let mut play = play_mut(&mut app);
    assert!(play.session.bot_plays(Action::Attack(vergos[1])));
    assert!(play.session.bot_plays(Action::Pick(leader)));
    assert_eq!(play.session.at_once(), None, "the next question is asked");
}

/// The button ends with the turn: once the turn has passed, the use is forgotten.
#[test]
fn it_ends_with_the_turn() {
    let dir = TempDir::new("ui-ask-again-turn");
    let mut app = board_app(&dir.0, First::Me, 1);
    let (yamato, _, _) = yamato_used_once(&mut app);
    let card = card_entity(&mut app, yamato);
    activate(&mut app, card);
    assert!(texts(&mut app).iter().any(|t| t == "Ask me again"));
    {
        let mut play = play_mut(&mut app);
        assert!(play.session.bot_plays(Action::EndTurn), "the bot ends its turn");
        play.dirty = true;
    }
    updates(&mut app, 3);
    assert!(!play(&app).session.can_ask_again(yamato));
    assert!(texts(&mut app).iter().all(|t| t != "Ask me again"), "no button is left");
}

/// A move of the bot's keeps the card I selected selected while it is still on the table, so Ask
/// me again can be reached while the bot decides.
#[test]
fn a_bot_move_keeps_the_selection() {
    let dir = TempDir::new("ui-bot-keeps-selection");
    let mut app = board_app(&dir.0, First::Me, 1);
    let (yamato, _, _) = yamato_used_once(&mut app);
    let card = card_entity(&mut app, yamato);
    activate(&mut app, card);
    assert_eq!(play(&app).selected, Some(yamato));
    for _ in 0..3 {
        if play(&app).session.waiting() != Waiting::Bot {
            break;
        }
        send(&mut app, UiCommand::NextBotMove);
        updates(&mut app, 2);
        assert_eq!(play(&app).selected, Some(yamato), "move {}", serial(&app));
    }
}
