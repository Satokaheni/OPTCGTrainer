//! Screenshot mode: rocks (me, Player 1, I go first) against buggy_user unless `--mine` and
//! `--bots` say otherwise, N moves in, saved as a PNG, then the app exits. `--start-screen` shoots
//! the start screen instead. `--put-back`, `--effect-step`, `--tray`, `--bot-effect`, `--hand`,
//! `--bot-hand`, `--many-picks`, `--attack`, `--don`, `--cost-don` and `--trash-cards` play on
//! until each of the positions they name holds (`Until`). `--many-picks` then selects the cards, `--drag` holds
//! a put-back card mid-drag, `--trash` opens the trash viewer and `--scroll-trash` scrolls it
//! to its end.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::session::{First, GameSetup, Waiting};

use crate::art::CardArt;
use crate::driver::BotSpeed;
use crate::{Library, Play, ShotSpec, TrashList, UiCommand, Until, Whose};

/// Frames drawn before the shot, so the layout and the pictures settle.
const SETTLE_FRAMES: u32 = 20;
/// The most frames the shot waits for pictures still loading.
const MAX_FRAMES: u32 = 600;

#[derive(Resource)]
pub(crate) struct Shot {
    spec: ShotSpec,
    seed: u64,
    stage: Stage,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Begin,
    Playing,
    Settling(u32),
    Saving,
}

pub(crate) fn build(app: &mut App, spec: ShotSpec, seed: u64) {
    app.insert_resource(Shot {
        spec,
        seed,
        stage: Stage::Begin,
    })
    .add_systems(Update, step.after(crate::driver::drive));
}

fn step(
    mut commands: Commands,
    mut shot: ResMut<Shot>,
    play: Option<ResMut<Play>>,
    library: Res<Library>,
    art: Option<Res<CardArt>>,
    mut out: MessageWriter<UiCommand>,
    mut exit: MessageWriter<AppExit>,
) {
    match shot.stage {
        Stage::Begin if shot.spec.start_screen => shot.stage = Stage::Settling(0),
        Stage::Begin => {
            let deck = |name: &str| {
                library
                    .decks
                    .iter()
                    .find(|d| d.file.name == name)
                    .map(|d| d.file.clone())
            };
            let [mine, bots] = &shot.spec.decks;
            let (Some(mine), Some(bots)) = (deck(mine), deck(bots)) else {
                error!("screenshot mode needs decks/{mine}.txt and decks/{bots}.txt");
                exit.write(AppExit::error());
                return;
            };
            out.write(UiCommand::Start(GameSetup {
                mine,
                bots,
                me: Seat::P0,
                first: First::Me,
                seed: shot.seed,
            }));
            shot.stage = Stage::Playing;
        }
        Stage::Playing => {
            let Some(mut play) = play else { return };
            play.speed = BotSpeed::Step;
            let mut rng = Rng::new(shot.seed ^ 0x5407_5407);
            let there = |play: &Play| shot.spec.until.iter().all(|&u| holds(play, u));
            while play.session.serial() < u64::from(shot.spec.moves) || !there(&play) {
                match play.session.waiting() {
                    Waiting::Me => {
                        let n = u32::try_from(play.session.options().len()).expect("few options");
                        let index = rng.below(n) as usize;
                        let serial = play.session.serial();
                        play.session
                            .choose(serial, index)
                            .expect("an offered option plays");
                    }
                    Waiting::Bot => {
                        play.session.bot_move();
                    }
                    Waiting::Over(_) => break,
                }
            }
            if !there(&play) {
                warn!("the game ended before {:?}", shot.spec.until);
            }
            let board = play.session.board(false);
            info!(
                "the shot is at move {}, my hand {}, the bot's {}, Life {} and {}",
                play.session.serial(),
                board.me.hand.len(),
                board.opp.hand_count,
                board.me.life_count,
                board.opp.life_count
            );
            if let Some(id) = shot.spec.select.clone() {
                while play.session.waiting() == Waiting::Bot {
                    play.session.bot_move();
                }
                let board = play.session.board(false);
                let mine = std::iter::once(&board.me.leader)
                    .chain(&board.me.characters)
                    .chain(&board.me.stage)
                    .chain(&board.me.hand)
                    .chain(board.tray.iter().flat_map(|t| &t.cards));
                let card = library.db.idx(&id);
                match mine.filter(|b| Some(b.card) == card).find_map(|b| b.uid) {
                    Some(uid) => play.selected = Some(uid),
                    None => {
                        warn!(
                            "--select {id}: none of my cards on the table, in hand or in the prompt"
                        )
                    }
                }
            }
            play.show_all = shot.spec.show_all;
            if shot.spec.trash.is_some() {
                play.trash = shot.spec.trash;
            }
            if shot.spec.pick {
                select_most(&mut play);
            }
            play.hovered = shot.spec.detail.as_deref().and_then(|id| {
                let card = library.db.idx(id);
                if card.is_none() {
                    warn!("--detail {id}: no such card");
                }
                card.map(Into::into)
            });
            play.dirty = true;
            shot.stage = Stage::Settling(0);
        }
        Stage::Settling(frames) => {
            if shot.spec.drag && frames == DRAG_FRAME {
                commands.queue(hold_a_drag);
            }
            if shot.spec.scroll_trash && frames == DRAG_FRAME {
                commands.queue(scroll_trash_to_end);
            }
            let settled = art.as_ref().is_none_or(|a| a.settled());
            if frames < MAX_FRAMES && (frames < SETTLE_FRAMES || !settled) {
                shot.stage = Stage::Settling(frames + 1);
                return;
            }
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(shot.spec.path.clone()))
                .observe(
                    |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                        exit.write(AppExit::Success);
                    },
                );
            shot.stage = Stage::Saving;
        }
        Stage::Saving => {}
    }
}

/// Whether the game is at the position `until` names.
fn holds(play: &Play, until: Until) -> bool {
    let board = play.session.board(false);
    let mine = play.session.waiting() == Waiting::Me;
    match until {
        Until::PutBack(n) => mine && board.arrange.is_some_and(|a| a.cards.len() >= n),
        Until::EffectStep => board.step.is_some() && !play.session.nothing_to_choose(),
        Until::Tray(n) => mine && board.tray.is_some_and(|t| t.cards.len() >= n),
        Until::BotEffect => play.session.waiting() == Waiting::Bot && board.resolving.is_some(),
        Until::Hand(n) => board.me.hand.len() >= n,
        Until::BotHand(n) => usize::from(board.opp.hand_count) >= n,
        Until::ManyPicks => mine && board.many.is_some(),
        Until::Attack(whose) => {
            board.battle.is_some_and(|b| b.defender.is_some())
                && board.my_turn == (whose == Whose::Mine)
        }
        Until::Don(n) => {
            usize::from(board.me.don_active + board.me.don_rested) >= n
                && board.me.leader.don > 0
                && board.me.characters.iter().any(|c| c.don > 0)
        }
        Until::CostDon(n) => {
            let sides = [&board.me, &board.opp];
            sides
                .iter()
                .any(|s| usize::from(s.don_active + s.don_rested) >= n && s.don_rested > 0)
                && sides.iter().any(|s| s.leader.don > 0)
                && sides.iter().any(|s| s.characters.iter().any(|c| c.don > 0))
        }
        Until::Trash(Whose::Mine, n) => board.me.trash.len() >= n,
        Until::Trash(Whose::Bots, n) => board.opp.trash.len() >= n,
    }
}

/// Scrolls the trash viewer to its end, as the wheel would.
fn scroll_trash_to_end(world: &mut World) {
    let mut q = world.query_filtered::<(&ComputedNode, &mut ScrollPosition), With<TrashList>>();
    let Some((node, mut at)) = q.iter_mut(world).next() else {
        warn!("--scroll-trash: the trash viewer isn't open");
        return;
    };
    let room = (node.content_size() - node.size()) * node.inverse_scale_factor;
    at.y = room.y.max(0.0);
}

/// Selects the cards of my step that picks several, in order, as many as it takes.
fn select_most(play: &mut Play) {
    let Some(many) = play.session.board(false).many else {
        warn!("--many-picks: no step that picks several");
        return;
    };
    let mut picked = Vec::new();
    for &uid in &many.cards {
        picked.push(uid);
        if !play.session.picks_fit(&picked) {
            picked.pop();
        }
        if picked.len() == many.most {
            break;
        }
    }
    play.picked = Some((play.session.serial(), picked));
}

/// The settling frame the drag starts at: the row is laid out by then.
const DRAG_FRAME: u32 = 10;

/// Drags the first put-back card past the middle of the second, as picking would, and leaves it
/// held there.
fn hold_a_drag(world: &mut World) {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerDrag, PointerDragStart};
    use bevy::picking::pointer::{Location, PointerButton, PointerId};
    use bevy::ui::UiGlobalTransform;
    use bevy::window::WindowRef;
    let mut q = world.query::<(
        Entity,
        &crate::PutBackCard,
        &ComputedNode,
        &UiGlobalTransform,
    )>();
    let mut cards: Vec<(Entity, Vec2, Vec2)> = q
        .iter(world)
        .map(|(e, _, node, at)| {
            let scale = node.inverse_scale_factor;
            (e, at.translation * scale, node.size() * scale)
        })
        .collect();
    cards.sort_by(|a, b| {
        (a.1.y.round(), a.1.x)
            .partial_cmp(&(b.1.y.round(), b.1.x))
            .expect("placed")
    });
    let [(card, start, _), (_, next, size), ..] = cards[..] else {
        warn!("--drag: no put-back of two cards");
        return;
    };
    let Some(window) = world
        .query_filtered::<Entity, With<bevy::window::PrimaryWindow>>()
        .iter(world)
        .next()
    else {
        return;
    };
    let pointer = |at: Vec2| {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::Window(
                    WindowRef::Entity(window)
                        .normalize(Some(window))
                        .expect("the window"),
                ),
                position: at,
            },
        )
    };
    let to = next + Vec2::new(size.x * 0.2, -size.y * 0.15);
    world.trigger(PointerDragStart {
        entity: card,
        pointer: pointer(start),
        button: PointerButton::Primary,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
    });
    world.flush();
    world.trigger(PointerDrag {
        entity: card,
        pointer: pointer(to),
        button: PointerButton::Primary,
        distance: to - start,
        delta: to - start,
    });
}
